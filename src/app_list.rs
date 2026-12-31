use iced::{
  Element,
  widget::{column, scrollable},
};

use crate::{
  android::get_installed_apps,
  installed_app::{InstalledApp, Message},
};

pub struct AppList {
  apps: Vec<InstalledApp>,
}

impl AppList {
  pub fn new(app: &iced_android::AndroidApp) -> Self {
    let mut apps = get_installed_apps(app).unwrap();

    apps.sort_by(|a, b| a.label.cmp(&b.label));

    Self { apps }
  }
  pub fn view(&self) -> impl Into<Element<'_, Message>> {
    scrollable(column(self.apps.iter().map(|app| app.view().into())))
  }
}
