use iced::Element;

use crate::{app_list::AppList, installed_app::Message};

pub struct App {
  app_list: AppList,
}

impl App {
  pub fn new(app: &iced_android::AndroidApp) -> Self {
    let app_list = AppList::new(app);

    Self { app_list }
  }

  pub fn view(&self) -> impl Into<Element<'_, Message>> {
    self.app_list.view()
  }

  pub fn update(&mut self, _message: Message) {}
}
