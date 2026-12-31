use iced::{
  Element,
  widget::{button, image, text},
};
use iced_android::AndroidApp;

use crate::android::launch_app;

#[derive(Debug, Clone)]
pub struct InstalledApp {
  pub label: String,
  pub package_name: String,
  pub icon: image::Handle,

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
    button(text(&self.label).size(50).line_height(1.5))
      .on_press(InstalledAppMessage::Launch)
      .into()
  }

  pub fn update(&self, message: InstalledAppMessage) {
    match message {
      InstalledAppMessage::Launch => launch_app(&self.app, &self.package_name),
    };
  }
}
