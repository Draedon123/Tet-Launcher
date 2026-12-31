use iced::Element;

use crate::{
  app_list::{AppList, AppListMessage},
  log_info,
};

pub struct App {
  app_list: AppList,
}

impl App {
  pub fn new(app: &iced_android::AndroidApp) -> Self {
    log_info!("Creating App");

    let app_list = AppList::new(app);

    Self { app_list }
  }

  pub fn view(&self) -> Element<'_, AppListMessage> {
    self.app_list.view()
  }

  pub fn update(&mut self, message: AppListMessage) {
    self.app_list.update(message);
  }
}
