mod app;

pub use app::App;
use iced::window;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: iced_android::AndroidApp) {
  android_logger::init_once(
    android_logger::Config::default().with_max_level(log::LevelFilter::Trace),
  );

  log::info!("Tet Launcher starting");

  iced_android::init(app);
  let _ = run();
}

pub fn run() -> iced::Result {
  let mut app = iced::application(App::new, App::update, App::view)
    .default_font(iced_android::DEFAULT_FONT)
    .window(window::Settings {
      transparent: true,
      ..Default::default()
    })
    .style(|_, _| iced::theme::Style {
      background_color: iced::Color::TRANSPARENT,
      text_color: iced::Color::WHITE,
    });

  for font in iced_android::fonts() {
    app = app.font(font);
  }

  app.run()
}
