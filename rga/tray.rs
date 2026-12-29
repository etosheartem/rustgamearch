use crate::worker::Event;
use std::sync::mpsc::Sender;
pub struct Tray(pub Sender<Event>);
impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "rustgamearch".into()
    }
    fn title(&self) -> String {
        "RGA · Игровой помощник".into()
    }
    fn icon_name(&self) -> String {
        "camera-photo".into()
    }
    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        let _ = self.0.send(Event::Show);
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;
        [
            ("Открыть RGA", Event::Show),
            ("Отправить кадр", Event::Manual),
            ("Остановить", Event::Pause),
            ("Выйти", Event::Exit),
        ]
        .into_iter()
        .map(|(label, event)| {
            StandardItem {
                label: label.into(),
                activate: Box::new(move |s: &mut Self, _| {
                    let _ = s.0.send(event);
                }),
                ..Default::default()
            }
            .into()
        })
        .collect()
    }
}
