use std::time::Instant;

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
    let start = Instant::now();
    let mut apps = get_installed_apps(app);
    let end = Instant::now();

    let elapsed_ms = (end - start).as_secs_f32() * 1000.0;
    log_info!("Took {elapsed_ms:.2}ms to fetch all installed apps");

    apps.sort_by_key(|app| app.label.to_lowercase());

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
