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
    let v = b.evaluate(&format!("({script})('{action}','{data}')"))?;
    match v.as_str() {
        Some("challenge") => Err("Пройдите проверку Cloudflare в Chromium"),
        Some("form") => Err("Не найдено поле ввода Voice"),
        Some("voice") => Err("Включите голосовой режим в ChatGPT"),
        Some("limit") => Err("Достигнут лимит ChatGPT"),
        Some("draft") => Err("Очистите черновик и вложения"),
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
    b.eval("document.title='Один момент...'");
    assert_eq!(busy(&mut b), Err("Пройдите проверку Cloudflare в Chromium"));
    b.eval("document.title='ChatGPT'");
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

#[test]
fn mobile_and_cancel() {
    let mut b = crate::browser::fixture();
    b.eval(r#"document.body.innerHTML='<form><textarea id="mobile-composer-prompt"></textarea><input type=file id="octane-mobile-composer-photos-input"><input type=file><button type=submit aria-label="Отправить сообщение"></button></form><button aria-label="Завершить голосовой режим"></button>';
    let sent=0;
    const form=document.querySelector('form');
    form.onsubmit=e=>{e.preventDefault();sent++;form.lastChild.remove()};
    form.onchange=e=>{if(e.target.id==='octane-mobile-composer-photos-input')form.insertAdjacentHTML('beforeend','<i data-testid="attachment"></i>')};
    true"#).unwrap();
    let jpeg = crate::capture::jpeg(&image::DynamicImage::new_rgb8(80, 50)).unwrap();
    let active = AtomicBool::new(true);
    send(&mut b, &jpeg, &active).unwrap();
    b.eval("form.querySelector('button').disabled=true");
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(350));
            active.store(false, Ordering::SeqCst);
        });
        assert_eq!(send(&mut b, &jpeg, &active), Err("Остановлено"));
    });
    assert_eq!(b.eval("sent"), Some(serde_json::json!(1)));
}

#[test]
fn integrated_voice() {
    let mut b = crate::browser::fixture();
    b.eval(r#"document.body.innerHTML='<textarea id="mobile-composer-prompt" hidden></textarea><form data-chatgpt-composer><div contenteditable="true" role="textbox"></div><button type="button" aria-label="Начать диктовать"></button><button type="submit"></button></form>';
    const form=document.querySelector('form'), mic=form.querySelector('button');
    let sent=0;
    form.onpaste=e=>{e.preventDefault();form.insertAdjacentHTML('beforeend','<img width=40 height=40 alt="JPEG">')};
    form.onsubmit=e=>{e.preventDefault();sent++;form.lastChild.remove()}; true"#).unwrap();
    assert!(busy(&mut b).is_err());
    for label in [
        "Включить микрофон",
        "Выключить микрофон",
        "Отключить микрофон",
        "Turn off microphone",
        "Unmute",
    ] {
        b.eval(&format!("mic.ariaLabel='{label}'"));
        assert_eq!(busy(&mut b), Ok(false));
    }
    b.eval("mic.ariaLabel='Включить микрофон'");
    let jpeg = crate::capture::jpeg(&image::DynamicImage::new_rgb8(80, 50)).unwrap();
    send(&mut b, &jpeg, &AtomicBool::new(true)).unwrap();
    assert_eq!(b.eval("sent"), Some(serde_json::json!(1)));
    b.eval("mic.hidden=true");
    assert!(busy(&mut b).is_err());
}

#[test]
fn full_hd_upload() {
    let mut b = crate::browser::fixture();
    b.eval(r#"document.body.innerHTML='<form><textarea id="prompt-textarea"></textarea><input type=file><button type=button data-testid="send-button" disabled></button></form><button data-testid="end-voice-mode-button"></button>';
      const form=document.querySelector('form'),send=form.lastChild;
      let received=0;
      form.onchange=async e=>{
        const file=e.target.files[0], frame=await createImageBitmap(file);
        if(frame.width!==1920 || frame.height!==1080) return;
        received=file.size;
        form.insertAdjacentHTML('beforeend','<i data-testid="attachment"></i>');
        send.disabled=false;
      };
      send.onclick=()=>form.lastChild.remove(); true"#).unwrap();
    let mut seed = 42u32;
    let frame = image::RgbImage::from_fn(1920, 1080, |_, _| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
    });
    let jpeg = crate::capture::jpeg(&frame.into()).unwrap();
    assert!(jpeg.len() > 1_000_000);
    send(&mut b, &jpeg, &AtomicBool::new(true)).unwrap();
    assert_eq!(b.eval("received"), Some(serde_json::json!(jpeg.len())));
}
