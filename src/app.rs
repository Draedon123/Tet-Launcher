use iced::{
  Element,
  widget::{button, column, text},
};

use crate::android::get_installed_apps;

pub struct App {
  counter: i32,
  app: iced_android::AndroidApp,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
  Increment,
  Decrement,
}

impl App {
  pub fn new(app: &iced_android::AndroidApp) -> Self {
    let apps = get_installed_apps(app).expect("[Tet Launcher] Error");

    apps
      .iter()
      .for_each(|app| log::info!("[Tet Launcher]: Found app: {app:?}"));

    Self {
      counter: 0,
      app: app.clone(),
    }
  }

  pub fn view(&self) -> impl Into<Element<'_, Message>> {
    column![
      button("+").on_press(Message::Increment),
      text(self.counter).size(50),
      button("-").on_press(Message::Decrement),
    ]
  }

  pub fn update(&mut self, message: Message) {
    match message {
      Message::Increment => {
        self.counter += 1;
      }
      Message::Decrement => {
        self.counter -= 1;
      }
    }
  }
}
