use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::{
        fd::AsRawFd,
        unix::{net::UnixStream, process::CommandExt},
    },
    process::{Child, Command, Stdio},
    time::Duration,
};

pub struct Browser {
    child: Child,
    input: BufReader<UnixStream>,
    output: UnixStream,
    id: u64,
    session: String,
}

impl Browser {
    fn command() -> Option<Command> {
        let profile = std::path::PathBuf::from(std::env::var_os("HOME")?)
            .join(".local/share/rustgamearch/chromium");
        let mut cmd = Command::new("/usr/lib/chromium/chromium");
        cmd.arg(format!("--user-data-dir={}", profile.display()))
            .arg("https://chatgpt.com/");
        Some(cmd)
    }
    pub fn login() -> Option<Child> {
        Self::command()?.spawn().ok()
    }
    pub fn open() -> Option<Self> {
        let mut b = Self::launch(Self::command()?)?;
        b.call("Browser.getVersion", json!({}))?;
        Some(b)
    }
    fn launch(mut cmd: Command) -> Option<Self> {
        let (output, read) = UnixStream::pair().ok()?;
        let (input, write) = UnixStream::pair().ok()?;
        input.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        output
            .set_write_timeout(Some(Duration::from_secs(5)))
            .ok()?;
        cmd.args([
            "--remote-debugging-pipe",
            "--no-first-run",
            "--no-default-browser-check",
        ])
        .stderr(Stdio::null());
        // Chromium expects private pipe endpoints on descriptors 3 and 4.
        unsafe {
            cmd.pre_exec(move || {
                let r = libc::fcntl(read.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 5);
                let w = libc::fcntl(write.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 5);
                if r < 0 || w < 0 || libc::dup2(r, 3) < 0 || libc::dup2(w, 4) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().ok()?;
        Some(Self {
            child,
            input: BufReader::new(input),
            output,
            id: 0,
            session: String::new(),
        })
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
    fn call(&mut self, method: &str, params: Value) -> Option<Value> {
        self.id += 1;
        let mut msg = json!({"method":method,"params":params,"id":self.id});
        if !self.session.is_empty() {
            msg["sessionId"] = json!(self.session)
        }
        let mut bytes = serde_json::to_vec(&msg).ok()?;
        bytes.push(0);
        self.output.write_all(&bytes).ok()?;
        loop {
            let mut buf = Vec::new();
            self.input.read_until(0, &mut buf).ok()?;
            buf.pop()?;
            let mut value: Value = serde_json::from_slice(&buf).ok()?;
            if value["id"] == self.id {
                return value.get_mut("result").map(Value::take);
            }
        }
    }
    pub fn attach(&mut self) -> Option<()> {
        if !self.session.is_empty() {
            let session = std::mem::take(&mut self.session);
            let _ = self.call("Target.detachFromTarget", json!({"sessionId":session}));
        }
        let targets = self.call("Target.getTargets", json!({}))?;
        let mut pages = targets["targetInfos"].as_array()?.iter().filter(|p| {
            p["type"] == "page"
                && p["url"].as_str().is_some_and(|s| {
                    s.starts_with("https://chatgpt.com/") || (cfg!(test) && s == "about:blank")
                })
        });
        let id = pages.next()?["targetId"].as_str()?;
        if pages.next().is_some() {
            return None;
        }
        self.session = self.call(
            "Target.attachToTarget",
            json!({"targetId":id,"flatten":true}),
        )?["sessionId"]
            .as_str()?
            .to_owned();
        Some(())
    }
    pub fn evaluate(&mut self, expression: &str) -> Result<Value, &'static str> {
        let Some(reply) = self.call(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"timeout":2500}),
        ) else {
            return Err(if self.alive() {
                "Вкладка не отвечает. Проверьте Voice"
            } else {
                "Chromium закрыт. Откройте Voice снова"
            });
        };
        if reply.get("exceptionDetails").is_some() {
            return Err("Ошибка скрипта на странице ChatGPT");
        }
        reply["result"]
            .get("value")
            .cloned()
            .ok_or("Страница не вернула результат")
    }

    #[cfg(test)]
    pub fn eval(&mut self, expression: &str) -> Option<Value> {
        self.evaluate(expression).ok()
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        self.session.clear();
        if self.alive() {
            let _ = self.call("Browser.close", json!({}));
            let _ = self.child.try_wait();
        }
    }
}
#[cfg(test)]
pub fn fixture() -> Browser {
    let mut cmd = Command::new("/usr/lib/chromium/chromium");
    cmd.args([
        "--headless",
        "--disable-gpu",
        "--disable-background-networking",
        "--incognito",
        "about:blank",
    ])
    .arg(format!(
        "--user-data-dir=/tmp/rga-fixture-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let mut b = Browser::launch(cmd).unwrap();
    for _ in 0..30 {
        if b.attach().is_some() {
            return b;
        }
        std::thread::sleep(Duration::from_millis(100))
    }
    panic!("Chromium не открыл тестовую вкладку")
}
#[test]
fn pipe() {
    assert_eq!(fixture().eval("2+2"), Some(json!(4)))
}
#[test]
#[ignore = "Открывает сайт в Chromium без отправки сообщений"]
fn site() {
    let mut b = Browser::open().unwrap();
    let mut attached = false;
    for _ in 0..30 {
        if !attached {
            attached = b.attach().is_some();
        }
        if attached && b.eval("location.origin==='https://chatgpt.com' && !!document.querySelector('#prompt-textarea,textarea#mobile-composer-prompt,form[data-chatgpt-composer]')")==Some(json!(true)) {
            let script = include_str!("voice.js");
            assert_eq!(b.eval(&format!("({script})('probe','')")),Some(json!("voice")));
            return
        }
        std::thread::sleep(Duration::from_millis(500))
    }
    panic!("Поле ввода не появилось")
}

#[test]
fn login_is_uncontrolled() {
    let cmd = Browser::command().unwrap();
    let args: Vec<_> = cmd.get_args().collect();
    assert_eq!(args.len(), 2);
    assert!(
        args[0]
            .to_string_lossy()
            .ends_with("/.local/share/rustgamearch/chromium")
    );
    assert_eq!(args[1], "https://chatgpt.com/");
}

#[test]
fn distinguish_page_error_from_closed_browser() {
    let mut b = fixture();
    assert_eq!(
        b.evaluate("throw new Error('test')"),
        Err("Ошибка скрипта на странице ChatGPT")
    );
    assert_eq!(b.evaluate("true"), Ok(json!(true)));
    b.session.clear();
    let _ = b.call("Browser.close", json!({}));
    b.child.wait().unwrap();
    assert_eq!(
        b.evaluate("true"),
        Err("Chromium закрыт. Откройте Voice снова")
    );
}
