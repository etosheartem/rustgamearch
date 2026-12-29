use crate::browser::Browser;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
const SCRIPT: &str = include_str!("voice.js");
pub type Result<T> = std::result::Result<T, &'static str>;
fn step(b: &mut Browser, action: &str, data: &str) -> Result<String> {
    let script = SCRIPT;
    #[cfg(test)]
    let script = script.replace(
        "location.origin !== 'https://chatgpt.com'",
        "location.href !== 'about:blank'",
    );
    let v = b
        .eval(&format!("({script})('{action}','{data}')"))
        .ok_or("Нет связи с Chromium")?;
    match v.as_str() {
        Some("voice") => Err("Включите голосовой режим в ChatGPT"),
        Some("limit") => Err("Достигнут лимит ChatGPT"),
        Some("draft") => Err("Очистите черновик и вложения"),
        Some("input") => Err("Не найдено поле для изображения"),
        Some("error") => Err("Ошибка ChatGPT. Проверьте вкладку"),
        Some(s @ ("busy" | "ready" | "attached" | "wait" | "clicked" | "done")) => Ok(s.into()),
        _ => Err("Проверьте страницу и голосовой режим"),
    }
}
pub fn busy(b: &mut Browser) -> Result<bool> {
    Ok(step(b, "probe", "")? == "busy")
}
pub fn send(b: &mut Browser, jpeg: &[u8], active: &AtomicBool) -> Result<()> {
    let check = || {
        if active.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err("Остановлено")
        }
    };
    check()?;
    if step(b, "attach", &STANDARD.encode(jpeg))? != "attached" {
        return Err("Разговор активен");
    }
    let mut action = "submit";
    for _ in 0..120 {
        std::thread::sleep(Duration::from_millis(250));
        check()?;
        match step(b, action, "")?.as_str() {
            "wait" => continue,
            "clicked" => action = "confirm",
            "done" => return Ok(()),
            _ => break,
        }
    }
    Err("Проверьте вложение в ChatGPT")
}
#[test]
fn local_voice() {
    let mut b = crate::browser::fixture();
    assert!(busy(&mut b).is_err());
    b.eval(r#"document.body.innerHTML='<form><div id="prompt-textarea"></div><input type=file><button type=button data-testid="send-button"></button></form><button data-testid="end-voice-mode-button"></button>';
 const form=document.querySelector('form'), box=form.firstChild, button=form.lastChild;
 let clicks=0;
 form.onchange=e=>{if(e.target.files[0].type==='image/jpeg') form.insertAdjacentHTML('beforeend','<i data-testid="attachment"></i>')};
 button.onclick=()=>{clicks++;form.lastChild.remove()};
 true"#).unwrap();
    assert!(!busy(&mut b).unwrap());
    b.eval("box.textContent='draft'");
    assert!(busy(&mut b).is_err());
    b.eval("box.textContent='';button.dataset.testid='stop-button'");
    assert!(busy(&mut b).unwrap());
    b.eval("button.dataset.testid='send-button'");
    let jpeg = crate::capture::jpeg(&image::DynamicImage::new_rgb8(200, 100)).unwrap();
    send(&mut b, &jpeg, &AtomicBool::new(true)).unwrap();
    assert!(send(&mut b, &jpeg, &AtomicBool::new(false)).is_err());
    assert_eq!(b.eval("clicks"), Some(serde_json::json!(1)));
    b.eval(r#"form.querySelector('input').remove(); form.dataset.chatgptComposer=''; button.type='submit'; button.removeAttribute('data-testid'); button.onclick=e=>{e.preventDefault();clicks++;form.lastChild.remove()};
    box.onpaste=e=>{if(e.clipboardData.files.length===1) form.insertAdjacentHTML('beforeend','<i data-testid="attachment"></i>')}"#);
    send(&mut b, &jpeg, &AtomicBool::new(true)).unwrap();
    assert_eq!(b.eval("clicks"), Some(serde_json::json!(2)));
    b.eval("button.dataset.testid='quota-error'");
    assert!(busy(&mut b).is_err())
}
