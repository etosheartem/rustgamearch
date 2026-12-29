use crate::{
    browser::Browser,
    capture,
    schedule::{Mode, Schedule},
    voice,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender},
    },
    time::{Duration, Instant},
};

pub enum Command {
    Login,
    Open,
    Check,
    Start(String, Mode, u64, Arc<AtomicBool>),
    Snap(Instant),
    Stop,
    Quit,
}
#[derive(Clone, Copy)]
pub enum Event {
    Login,
    Open,
    Check,
    Hide,
    Toggle,
    Status(&'static str),
    Stopped(&'static str),
    Show,
    Manual,
    Pause,
    Exit,
}
struct Run {
    output: String,
    clock: Schedule,
    active: Arc<AtomicBool>,
}
impl Run {
    fn tick(&mut self, b: &mut Browser, manual: bool, tx: &Sender<Event>) -> voice::Result<()> {
        let busy = voice::busy(b)?;
        let due = self.clock.due(busy, Instant::now());
        if busy || (!manual && !due) {
            let _ = tx.send(Event::Status(if busy {
                "Идёт разговор"
            } else {
                "Ожидание"
            }));
            return Ok(());
        }
        let _ = tx.send(Event::Status("Захват экрана"));
        let frame = capture::grab(&self.output).ok_or("Монитор недоступен")?;
        if self.clock.mode == Mode::Change {
            let sig = capture::signature(&frame);
            if !manual
                && self
                    .clock
                    .previous
                    .as_ref()
                    .is_none_or(|old| !capture::changed(old, &sig))
            {
                self.clock.previous.get_or_insert(sig);
                let _ = tx.send(Event::Status("Жду смены сцены"));
                return Ok(());
            }
            self.clock.previous = Some(sig);
        }
        let jpeg = capture::jpeg(&frame).ok_or("Ошибка кодирования JPEG")?;
        let _ = tx.send(Event::Status("Отправка кадра"));
        voice::send(b, &jpeg, &self.active)?;
        self.clock.sent(Instant::now());
        let _ = tx.send(Event::Status("Кадр отправлен"));
        Ok(())
    }
}
pub fn work(rx: Receiver<Command>, tx: Sender<Event>) {
    let mut login: Option<std::process::Child> = None;
    let mut browser: Option<Browser> = None;
    let mut run: Option<Run> = None;
    let mut last_tick = Instant::now();
    loop {
        let command = rx.recv_timeout(Duration::from_millis(800));
        let mut manual = false;
        match command {
            Ok(Command::Quit) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(Command::Stop) => {
                run = None;
                let _ = tx.send(Event::Stopped("Остановлено"));
                continue;
            }
            Ok(action @ (Command::Login | Command::Open)) => {
                let status = if login
                    .as_mut()
                    .is_some_and(|p| matches!(p.try_wait(), Ok(None)))
                {
                    "Сначала закройте окно входа Chromium"
                } else if browser.as_mut().is_some_and(Browser::alive) {
                    "Сначала закройте окно Voice"
                } else if matches!(action, Command::Login) {
                    login = Browser::login();
                    if login.is_some() {
                        "После входа закройте окно Chromium"
                    } else {
                        "Ошибка запуска Chromium"
                    }
                } else {
                    browser = Browser::open();
                    if browser.is_some() {
                        "Включите Voice в Chromium"
                    } else {
                        "Закройте Chromium профиля RGA и повторите"
                    }
                };
                let _ = tx.send(Event::Status(status));
                continue;
            }
            Ok(Command::Check) => {
                let msg = match browser.as_mut().filter(|_| run.is_none()) {
                    Some(b) => match b
                        .attach()
                        .ok_or("Оставьте одну вкладку ChatGPT")
                        .and_then(|_| voice::busy(b))
                    {
                        Ok(true) => "Voice подключён · идёт разговор",
                        Ok(false) => "Voice подключён · захват выключен",
                        Err(e) => e,
                    },
                    None => "Нажмите «Открыть Voice»",
                };
                let _ = tx.send(Event::Status(msg));
                continue;
            }
            Ok(Command::Start(output, mode, seconds, active)) => {
                let Some(b) = browser.as_mut().and_then(|b| {
                    b.attach()?;
                    Some(b)
                }) else {
                    let _ = tx.send(Event::Stopped("Нажмите «Открыть Voice»"));
                    continue;
                };
                if let Err(error) = voice::busy(b) {
                    let _ = tx.send(Event::Stopped(error));
                    continue;
                }
                run = Some(Run {
                    output,
                    clock: Schedule::new(mode, seconds, Instant::now()),
                    active,
                });
            }
            Ok(Command::Snap(at)) if at <= last_tick => continue,
            Ok(Command::Snap(_)) => manual = true,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if let (Some(r), Some(b)) = (&mut run, &mut browser)
            && r.active.load(Ordering::SeqCst)
            && let Err(e) = r.tick(b, manual, &tx)
        {
            run = None;
            let _ = tx.send(Event::Stopped(e));
        }
        last_tick = Instant::now();
    }
}
