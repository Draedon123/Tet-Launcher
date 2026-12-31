use iced::{
  Element, alignment,
  widget::{
    Image, button,
    image::{self, Handle},
    row, text,
  },
};
use iced_android::AndroidApp;

use crate::android::launch_app;

#[derive(Debug, Clone)]
pub struct InstalledApp {
  pub label: String,
  pub package_name: String,
  pub icon: Handle,

  app: AndroidApp,
}

#[derive(Debug, Clone)]
pub enum InstalledAppMessage {
  Launch,
}

impl InstalledApp {
  pub fn new(app: AndroidApp, label: String, package_name: String, icon: image::Handle) -> Self {
    Self {
      label,
      package_name,
      app,
      icon,
    }
  }

  pub fn view(&self) -> Element<'_, InstalledAppMessage> {
    row![
      Image::new(self.icon.clone()).width(50).height(50),
      button(text(&self.label).size(50).line_height(1.5)).on_press(InstalledAppMessage::Launch)
    ]
    .align_y(alignment::Vertical::Center)
    .spacing(10)
    .padding(10)
    .into()
  }

  pub fn update(&self, message: InstalledAppMessage) {
    match message {
      InstalledAppMessage::Launch => launch_app(&self.app, &self.package_name),
    };
  }
}
