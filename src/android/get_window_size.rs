use iced_android::AndroidApp;
use jni::{Env, JValue, jni_sig, jni_str, objects::JObject};

use crate::{android::common::run_on_main_thread, log_error, log_warn};

struct RoundedCorner {
  x: i32,
  y: i32,
  radius: i32,
}

pub fn get_window_size(android_app: &AndroidApp) -> iced::Rectangle {
  run_on_main_thread(android_app, |env| _get_window_size(android_app, env)).unwrap_or_else(
    |error| {
      log_error!("Error while fetching window size: {error}");

      iced::Rectangle::new(iced::Point::new(0.0, 0.0), iced::Size::new(0.0, 0.0))
    },
  )
}

// https://developer.android.com/reference/android/view/RoundedCorner
const POSITION_TOP_LEFT: i32 = 0;
const POSITION_TOP_RIGHT: i32 = 1;
const POSITION_BOTTOM_RIGHT: i32 = 2;
const POSITION_BOTTOM_LEFT: i32 = 3;

fn _get_window_size(
  android_app: &AndroidApp,
  env: &mut Env,
) -> jni::errors::Result<iced::Rectangle> {
  let activity =
    unsafe { JObject::from_raw(env, android_app.activity_as_ptr() as jni::sys::jobject) };

  let window = env
    .call_method(
      &activity,
      jni_str!("getWindow"),
      jni_sig!(() -> android.view.Window),
      &[],
    )?
    .into_object()?;

  let view = env
    .call_method(
      &window,
      jni_str!("getDecorView"),
      jni_sig!(() -> android.view.View),
      &[],
    )?
    .into_object()?;

  let window_insets = env
    .call_method(
      &view,
      jni_str!("getRootWindowInsets"),
      jni_sig!(() -> android.view.WindowInsets),
      &[],
    )?
    .into_object()?;

  if window_insets.is_null() {
    log_warn!("Window view not attached yet");
    return Ok(iced::Rectangle::default());
  }

  let corners = [
    POSITION_TOP_LEFT,
    POSITION_TOP_RIGHT,
    POSITION_BOTTOM_RIGHT,
    POSITION_BOTTOM_LEFT,
  ]
  .into_iter()
  .map(|corner| {
    let corner = env
      .call_method(
        &window_insets,
        jni_str!("getRoundedCorner"),
        jni_sig!((jint) -> android.view.RoundedCorner),
        &[JValue::Int(corner)],
      )
      .ok()?
      .into_object()
      .ok()?;

    let center = env
      .call_method(
        &corner,
        jni_str!("getCenter"),
        jni_sig!(() -> android.graphics.Point),
        &[],
      )
      .ok()?
      .into_object()
      .ok()?;

    let radius = env
      .call_method(&corner, jni_str!("getRadius"), jni_sig!(() -> jint), &[])
      .ok()?
      .into_int()
      .ok()?;

    let x = env
      .get_field(&center, jni_str!("x"), jni_sig!(jint))
      .ok()?
      .into_int()
      .ok()?;

    let y = env
      .get_field(&center, jni_str!("y"), jni_sig!(jint))
      .ok()?
      .into_int()
      .ok()?;

    Some(RoundedCorner { x, y, radius })
  })
  .collect::<Vec<_>>();

  let top_left = &corners[0];
  let top_right = &corners[1];
  let bottom_right = &corners[2];
  let bottom_left = &corners[3];

  let left = top_left
    .as_ref()
    .map(|corner| corner.x + corner.radius)
    .unwrap_or_default()
    .max(
      bottom_left
        .as_ref()
        .map(|corner| corner.x + corner.radius)
        .unwrap_or_default(),
    );
  let top = top_left
    .as_ref()
    .map(|corner| corner.y + corner.radius)
    .unwrap_or_default()
    .max(
      top_right
        .as_ref()
        .map(|corner| corner.y + corner.radius)
        .unwrap_or_default(),
    );
  let right = top_right
    .as_ref()
    .map(|corner| corner.x - corner.radius)
    .unwrap_or_else(|| {
      env
        .call_method(&view, jni_str!("getRight"), jni_sig!(() -> jint), &[])
        .and_then(|value| value.into_int())
        .unwrap_or(i32::MAX)
    })
    .min(
      bottom_right
        .as_ref()
        .map(|corner| corner.x + corner.radius)
        .unwrap_or_else(|| {
          env
            .call_method(&view, jni_str!("getRight"), jni_sig!(() -> jint), &[])
            .and_then(|value| value.into_int())
            .unwrap_or(i32::MAX)
        }),
    );
  let bottom = bottom_left
    .as_ref()
    .map(|corner| corner.y - corner.radius)
    .unwrap_or_else(|| {
      env
        .call_method(&view, jni_str!("getBottom"), jni_sig!(() -> jint), &[])
        .and_then(|value| value.into_int())
        .unwrap_or(i32::MAX)
    })
    .min(
      bottom_right
        .as_ref()
        .map(|corner| corner.y - corner.radius)
        .unwrap_or_else(|| {
          env
            .call_method(&view, jni_str!("getBottom"), jni_sig!(() -> jint), &[])
            .and_then(|value| value.into_int())
            .unwrap_or(i32::MAX)
        }),
    );

  let resources = env
    .call_method(
      &activity,
      jni_str!("getResources"),
      jni_sig!(() -> android.content.res.Resources),
      &[],
    )?
    .into_object()?;

  let display_metrics = env
    .call_method(
      &resources,
      jni_str!("getDisplayMetrics"),
      jni_sig!(() -> android.util.DisplayMetrics),
      &[],
    )?
    .into_object()?;

  let density = env
    .get_field(&display_metrics, jni_str!("density"), jni_sig!(jfloat))?
    .into_float()?;

  Ok(iced::Rectangle::new(
    iced::Point::new(left as f32 / density, top as f32 / density),
    iced::Size::new(
      (right - left) as f32 / density,
      (bottom - top) as f32 / density,
    ),
  ))
}
