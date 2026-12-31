use iced::{Element, widget::text};

#[derive(Debug, Clone)]
pub struct InstalledApp {
  pub label: String,
  pub package_name: String,
}

pub enum Message {}

impl InstalledApp {
  pub fn view(&self) -> impl Into<Element<'_, Message>> {
    text(&self.label).size(50).line_height(1.5)
  }
}
