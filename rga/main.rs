mod browser;
mod capture;
mod schedule;
mod tray;
mod voice;
mod worker;
use gtk::{
    Button, CheckButton, ComboBoxText, Label,
    Orientation::{Horizontal, Vertical},
    Window, WindowType, glib,
    prelude::*,
};
use gtk_layer_shell::{Edge, Layer, LayerShell};
use ksni::blocking::TrayMethods;
use schedule::Mode;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use worker::{Command, Event};

fn main() {
    if gtk::init().is_err() || !gtk_layer_shell::is_supported() {
        eprintln!("Запустите RGA в сессии Hyprland");
        std::process::exit(1)
    }
    let (tx, rx) = mpsc::channel();
    let (events, queue) = mpsc::channel();
    let results = events.clone();
    let worker = std::thread::spawn(move || worker::work(rx, results));
    let tray = tray::Tray(events.clone()).spawn().ok();
    let screen = gtk::gdk::Screen::default().unwrap();
    let css = gtk::CssProvider::new();
    css.load_from_data(include_bytes!("style.css")).unwrap();
    gtk::StyleContext::add_provider_for_screen(
        &screen,
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let window = Window::new(WindowType::Toplevel);
    window.set_title("RGA · rustgamearch");
    window.set_default_size(490, -1);
    window.set_resizable(false);
    let root = gtk::Box::new(Vertical, 15);
    root.set_margin(24);
    window.add(&root);
    let heading = Label::new(None);
    heading.set_markup("<span foreground='#6fe6c4' size='xx-large' weight='bold'>RGA</span>    <b>Игровой помощник</b>");
    heading.set_xalign(0.);
    root.add(&heading);
    let actions = gtk::Box::new(Horizontal, 10);
    actions.set_homogeneous(true);
    let login = Button::with_label("Войти в ChatGPT");
    let open = Button::with_label("Открыть Voice");
    actions.add(&login);
    actions.add(&open);
    let check = Button::with_label("Проверить Voice");
    actions.add(&check);
    root.add(&actions);
    let hint = Label::new(Some(
        "После входа закройте Chromium и нажмите
«Открыть Voice». Включите голосовой режим.",
    ));
    hint.set_xalign(0.);
    root.add(&hint);
    let settings = gtk::Box::new(Vertical, 10);
    root.add(&settings);
    let row = |name: &str| {
        let line = gtk::Box::new(Horizontal, 12);
        let label = Label::new(Some(name));
        label.set_xalign(0.);
        line.pack_start(&label, true, true, 0);
        let combo = ComboBoxText::new();
        combo.set_width_request(240);
        line.add(&combo);
        settings.add(&line);
        combo
    };
    let monitor = row("Весь монитор");
    let screens = capture::monitors();
    for s in &screens {
        monitor.append_text(&s.name)
    }
    monitor.set_active(Some(0));
    let mode = row("Когда отправлять");
    for item in ["После паузы", "По интервалу", "При смене сцены"]
    {
        mode.append_text(item)
    }
    mode.set_active(Some(0));
    let delay = row("Пауза / интервал");
    for s in [10, 15, 30, 60] {
        delay.append_text(&format!("{s} сек."))
    }
    delay.set_active(Some(0));
    let consent = CheckButton::with_label("Разрешаю отправлять весь экран в ChatGPT");
    settings.add(&consent);
    let warning = Label::new(Some("В кадр попадут уведомления и другие окна."));
    warning.set_xalign(0.);
    warning.set_widget_name("warning");
    settings.add(&warning);
    let overlay = CheckButton::with_label("Показывать статус поверх игры");
    overlay.set_active(true);
    root.add(&overlay);
    let controls = gtk::Box::new(Horizontal, 10);
    controls.set_homogeneous(true);
    root.add(&controls);
    let start = Button::with_label("Начать");
    start.set_widget_name("primary");
    let snap = Button::with_label("Отправить кадр");
    controls.add(&start);
    controls.add(&snap);
    let status = Label::new(Some(if screens.is_empty() {
        "Мониторы Hyprland не найдены"
    } else {
        "Захват выключен"
    }));
    status.set_widget_name("status");
    root.add(&status);
    let bottom = gtk::Box::new(Horizontal, 10);
    bottom.set_homogeneous(true);
    root.add(&bottom);
    let hide = Button::with_label("Свернуть в трей");
    hide.set_sensitive(tray.is_some());
    bottom.add(&hide);
    let quit = Button::with_label("Выйти");
    bottom.add(&quit);
    let (hud, badge) = overlay_window();
    let active = Arc::new(AtomicBool::new(false));
    let mut running = false;
    let mut stopping = false;
    let buttons = [
        (&start, Event::Toggle),
        (&snap, Event::Manual),
        (&quit, Event::Exit),
        (&login, Event::Login),
        (&open, Event::Open),
        (&check, Event::Check),
        (&hide, Event::Hide),
    ];
    for (button, event) in buttons {
        let sender = events.clone();
        button.connect_clicked(move |_| {
            let _ = sender.send(event);
        });
    }
    let close = if tray.is_some() {
        Event::Hide
    } else {
        Event::Exit
    };
    let sender = events.clone();
    window.connect_delete_event(move |_, _| {
        let _ = sender.send(close);
        glib::Propagation::Stop
    });
    glib::unix_signal_add_local(libc::SIGUSR1, move || {
        let _ = events.send(Event::Manual);
        glib::ControlFlow::Continue
    });
    window.show_all();
    start.set_sensitive(false);
    snap.set_sensitive(false);
    glib::timeout_add_local(Duration::from_millis(75), move || {
        for event in queue.try_iter() {
            match event {
                Event::Show => window.present(),
                Event::Hide => window.hide(),
                Event::Login => {
                    let _ = tx.send(Command::Login);
                }
                Event::Check => {
                    let _ = tx.send(Command::Check);
                }
                Event::Open => {
                    let _ = tx.send(Command::Open);
                }
                Event::Exit => {
                    active.store(false, Ordering::SeqCst);
                    let _ = tx.send(Command::Quit);
                    gtk::main_quit();
                    return glib::ControlFlow::Break;
                }
                Event::Toggle if !running => {
                    if let Some(output) = monitor
                        .active()
                        .and_then(|i| screens.get(i as usize))
                        .filter(|_| consent.is_active())
                    {
                        if let Some(display) = gtk::gdk::Display::default()
                            .and_then(|d| d.monitor_at_point(output.x + 1, output.y + 1))
                        {
                            hud.set_monitor(&display);
                        }
                        let m = [Mode::Idle, Mode::Interval, Mode::Change]
                            [mode.active().unwrap_or(0) as usize];
                        let secs = [10, 15, 30, 60][delay.active().unwrap_or(0) as usize];
                        active.store(true, Ordering::SeqCst);
                        running = true;
                        status.set_text("Проверка Voice…");
                        let _ =
                            tx.send(Command::Start(output.name.clone(), m, secs, active.clone()));
                    }
                }
                Event::Toggle | Event::Pause if running && !stopping => {
                    stopping = true;
                    active.store(false, Ordering::SeqCst);
                    let _ = tx.send(Command::Stop);
                }
                Event::Manual if running && !stopping => {
                    let _ = tx.send(Command::Snap(std::time::Instant::now()));
                }
                Event::Status(msg) => status.set_text(msg),
                Event::Stopped(msg) => {
                    running = false;
                    stopping = false;
                    active.store(false, Ordering::SeqCst);
                    consent.set_active(false);
                    status.set_text(msg);
                    window.present();
                }
                _ => {}
            }
        }
        settings.set_sensitive(!running);
        actions.set_sensitive(!running);
        start.set_label(if running {
            "Остановить"
        } else {
            "Начать"
        });
        start.set_sensitive(
            !stopping && (running || consent.is_active() && monitor.active().is_some()),
        );
        snap.set_sensitive(running && !stopping);
        if running && overlay.is_active() {
            badge.set_text(&format!("●  RGA   ·   {}", status.text()));
            hud.show_all()
        } else {
            hud.hide()
        }
        glib::ControlFlow::Continue
    });
    gtk::main();
    let _ = worker.join();
}

fn overlay_window() -> (Window, Label) {
    let hud = Window::new(WindowType::Toplevel);
    hud.init_layer_shell();
    hud.set_namespace("rustgamearch");
    hud.set_layer(Layer::Overlay);
    for edge in [Edge::Top, Edge::Right] {
        hud.set_anchor(edge, true);
        hud.set_layer_shell_margin(edge, 18)
    }
    hud.set_keyboard_mode(gtk_layer_shell::KeyboardMode::None);
    hud.connect_realize(|w| w.input_shape_combine_region(Some(&gtk::cairo::Region::create())));
    let badge = Label::new(None);
    badge.set_widget_name("badge");
    hud.add(&badge);
    (hud, badge)
}

#[test]
#[ignore = "Требуются Hyprland и работающий трей"]
fn desktop() {
    gtk::init().unwrap();
    assert!(gtk_layer_shell::is_supported());
    let (tx, rx) = mpsc::channel();
    let _tray = tray::Tray(tx).spawn().unwrap();
    let (hud, badge) = overlay_window();
    badge.set_text("RGA · Проверка");
    hud.show_all();
    glib::timeout_add_local_once(Duration::from_millis(650), gtk::main_quit);
    gtk::main();
    assert!(hud.is_mapped());
    let layers = std::process::Command::new("hyprctl")
        .args(["-j", "layers"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&layers.stdout).contains("rustgamearch"));
    hud.hide();
    assert!(rx.try_recv().is_err());
}
