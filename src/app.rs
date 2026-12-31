use iced::{Element, Length, widget::container};
use iced_android::AndroidApp;

use crate::{
  android::get_window_size,
  app_list::{AppList, AppListMessage},
  log_info,
};

pub struct App {
  app_list: AppList,
  android_app: AndroidApp,
}

impl App {
  pub fn new(app: iced_android::AndroidApp) -> Self {
    log_info!("Creating App");

    let app_list = AppList::new(&app);

    Self {
      app_list,
      android_app: app,
    }
  }

  pub fn view(&self) -> Element<'_, AppListMessage> {
    let window = get_window_size(&self.android_app);

    log_info!(
      "Window position: ({}, {}). Window dimensions: {}x{}",
      window.x,
      window.y,
      window.width,
      window.height
    );

    let content_rect = self.android_app.content_rect();
    log_info!(
      "Content rect. Top, bottom, left, right: {}, {}, {}, {}",
      content_rect.top,
      content_rect.bottom,
      content_rect.left,
      content_rect.right
    );

    let native_window = self.android_app.native_window().unwrap();
    log_info!(
      "Native dimensions: {}x{}",
      native_window.width(),
      native_window.height()
    );

    container(
      container(self.app_list.view())
        .width(window.width)
        .height(window.height)
        .style(container::bordered_box),
    )
    .center(Length::Fill)
    .into()
  }

  pub fn update(&mut self, message: AppListMessage) {
    self.app_list.update(message);
  }
}
