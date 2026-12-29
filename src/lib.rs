mod app;

pub use app::App;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: iced_android::AndroidApp) {
  iced_android::init(app);
  let _ = run();
}

pub fn run() -> iced::Result {
  let mut app =
    iced::application(App::new, App::update, App::view).default_font(iced_android::DEFAULT_FONT);

  for font in iced_android::fonts() {
    app = app.font(font);
  }

  app.run()
}
