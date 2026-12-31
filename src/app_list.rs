use iced::{
  Element, Length,
  widget::{column, scrollable},
};

use crate::{
  android::get_installed_apps,
  installed_app::{InstalledApp, InstalledAppMessage},
  log_info,
};

pub struct AppList {
  apps: Vec<InstalledApp>,
}

#[derive(Debug, Clone)]
pub enum AppListMessage {
  InstalledApp(String, InstalledAppMessage),
}

impl AppList {
  pub fn new(app: &iced_android::AndroidApp) -> Self {
    log_info!("Creating AppList");
    let mut apps = get_installed_apps(app);

    apps.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));

    Self { apps }
  }

  pub fn view(&self) -> Element<'_, AppListMessage> {
    scrollable(column(self.apps.iter().map(|app| {
      app
        .view()
        .map(|message| AppListMessage::InstalledApp(app.package_name.clone(), message))
    })))
    .spacing(10)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
  }

  pub fn update(&self, message: AppListMessage) {
    match message {
      AppListMessage::InstalledApp(package_name, message) => {
        let app = self
          .apps
          .iter()
          .find(|app| app.package_name == package_name);

        if let Some(app) = app {
          app.update(message);
        }
      }
    }
  }
}
