mod android;
mod app;
mod app_list;
mod installed_app;

use app::App;
use iced::window;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: iced_android::AndroidApp) {
  android_logger::init_once(
    android_logger::Config::default().with_max_level(log::LevelFilter::Trace),
  );

  log::info!("Tet Launcher starting");
  let app_clone = app.clone();

  iced_android::init(app);
  let _ = run(app_clone);
}

pub fn run(app: iced_android::AndroidApp) -> iced::Result {
  let mut app = iced::application(move || App::new(&app), App::update, App::view)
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
