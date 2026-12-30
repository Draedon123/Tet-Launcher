use iced::{
  Element,
  widget::{button, column, text},
};

#[derive(Default)]
pub struct App {
  counter: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
  Increment,
  Decrement,
}

impl App {
  pub fn new() -> Self {
    Self { counter: 0 }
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
