// JNI VS JAVA BENCHMARKS
// JNI: ~900ms
// JAVA: ~880ms

use iced::widget::image;
use iced_android::AndroidApp;
use jni::{
  Env, JValue, jni_sig, jni_str,
  objects::{JIntArray, JObject, JString},
};

use crate::{
  android::common::run_on_main_thread, installed_app::InstalledApp, log_error, log_info,
};

pub fn get_installed_apps(android_app: &AndroidApp) -> Vec<InstalledApp> {
  run_on_main_thread(android_app, |env| match option_env!("JAVA_IMPL") {
    Some("jni") => _get_installed_apps_jni(android_app, env),
    Some("java") | None => _get_installed_apps_java(android_app, env),
    // see build.rs
    _ => unreachable!(),
  })
  .unwrap_or_else(|error| {
    log_error!("Error while fetching installed apps: {error}");

    Vec::new()
  })
}

fn _get_installed_apps_jni(
  android_app: &AndroidApp,
  env: &mut Env,
) -> jni::errors::Result<Vec<InstalledApp>> {
  log_info!("Fetching installed apps via jni");

  let activity =
    unsafe { JObject::from_raw(env, android_app.activity_as_ptr() as jni::sys::jobject) };

  let package_manager = env
    .call_method(
      &activity,
      jni_str!("getPackageManager"),
      jni_sig!(() -> android.content.pm.PackageManager),
      &[],
    )?
    .into_object()?;

  let action_main = env.get_static_field(
    jni_str!("android.content.Intent"),
    jni_str!("ACTION_MAIN"),
    jni_sig!(java.lang.String),
  )?;

  let intent = env.new_object(
    jni_str!("android.content.Intent"),
    jni_sig!((java.lang.String, android.net.Uri) -> void),
    &[action_main.borrow(), JValue::Object(&JObject::null())],
  )?;

  let category_launcher = env.get_static_field(
    jni_str!("android.content.Intent"),
    jni_str!("CATEGORY_LAUNCHER"),
    jni_sig!(java.lang.String),
  )?;

  env.call_method(
    &intent,
    jni_str!("addCategory"),
    jni_sig!((java.lang.String) -> android.content.Intent),
    &[category_launcher.borrow()],
  )?;

  let apps_java = env
    .call_method(
      &package_manager,
      jni_str!("queryIntentActivities"),
      jni_sig!((android.content.Intent, jint) -> java.util.List),
      &[JValue::Object(&intent), JValue::Int(0)],
    )?
    .into_object()?;

  let num_apps = env
    .call_method(&apps_java, jni_str!("size"), jni_sig!(() -> jint), &[])?
    .into_int()?;

  log_info!("Found {} launchable apps", num_apps);

  let mut apps_rust = Vec::<InstalledApp>::with_capacity(num_apps as usize);

  for i in 0..num_apps {
    let resolve_info = env
      .call_method(
        &apps_java,
        jni_str!("get"),
        jni_sig!((jint) -> java.lang.Object),
        &[JValue::Int(i)],
      )?
      .into_object()?;

    let label_char_sequence = env
      .call_method(
        &resolve_info,
        jni_str!("loadLabel"),
        jni_sig!((android.content.pm.PackageManager) -> java.lang.CharSequence),
        &[JValue::Object(&package_manager)],
      )?
      .into_object()?;

    let label = env
      .call_method(
        label_char_sequence,
        jni_str!("toString"),
        jni_sig!(() -> java.lang.String),
        &[],
      )?
      .into_object()?;
    let label = JString::cast_local(env, label)?.try_to_string(env)?;

    let activity_info = env
      .get_field(
        &resolve_info,
        jni_str!("activityInfo"),
        jni_sig!(android.content.pm.ActivityInfo),
      )?
      .into_object()?;

    let package_name = env
      .get_field(
        &activity_info,
        jni_str!("packageName"),
        jni_sig!(java.lang.String),
      )?
      .into_object()?;
    let package_name = JString::cast_local(env, package_name)?.try_to_string(env)?;

    let icon = env
      .call_method(
        &activity_info,
        jni_str!("loadIcon"),
        jni_sig!((android.content.pm.PackageManager) -> android.graphics.drawable.Drawable),
        &[JValue::Object(&package_manager)],
      )?
      .into_object()?;

    let width = env
      .call_method(
        &icon,
        jni_str!("getIntrinsicWidth"),
        jni_sig!(() -> jint),
        &[],
      )?
      .into_int()?;

    let height = env
      .call_method(
        &icon,
        jni_str!("getIntrinsicHeight"),
        jni_sig!(() -> jint),
        &[],
      )?
      .into_int()?;

    let bitmap_config = env
      .get_static_field(
        jni_str!("android.graphics.Bitmap$Config"),
        jni_str!("ARGB_8888"),
        jni_sig!(android.graphics.Bitmap::Config),
      )?
      .into_object()?;

    let bitmap = env
      .call_static_method(
        jni_str!("android.graphics.Bitmap"),
        jni_str!("createBitmap"),
        jni_sig!((jint, jint, android.graphics.Bitmap::Config) -> android.graphics.Bitmap),
        &[
          JValue::Int(width),
          JValue::Int(height),
          JValue::Object(&bitmap_config),
        ],
      )?
      .into_object()?;

    let canvas = env.new_object(
      jni_str!("android.graphics.Canvas"),
      jni_sig!((android.graphics.Bitmap) -> void),
      &[JValue::Object(&bitmap)],
    )?;

    env.call_method(
      &icon,
      jni_str!("setBounds"),
      jni_sig!((jint, jint, jint, jint) -> void),
      &[
        JValue::Int(0),
        JValue::Int(0),
        JValue::Int(width),
        JValue::Int(height),
      ],
    )?;

    env.call_method(
      &icon,
      jni_str!("draw"),
      jni_sig!((android.graphics.Canvas) -> void),
      &[JValue::Object(&canvas)],
    )?;

    let num_pixels = (width * height) as usize;
    let pixels_array = JIntArray::new(env, num_pixels)?;

    env.call_method(
      &bitmap,
      jni_str!("getPixels"),
      jni_sig!(([jint], jint, jint, jint, jint, jint, jint) -> void),
      &[
        JValue::Object(&pixels_array),
        JValue::Int(0),
        JValue::Int(width),
        JValue::Int(0),
        JValue::Int(0),
        JValue::Int(width),
        JValue::Int(height),
      ],
    )?;

    let mut packed_argb = vec![0i32; num_pixels];
    pixels_array.get_region(env, 0, &mut packed_argb)?;

    let rgba = packed_argb
      .iter()
      .flat_map(|int| {
        let [a, r, g, b] = int.to_be_bytes();

        [r, g, b, a]
      })
      .collect::<Vec<_>>();

    assert_eq!(rgba.len(), 4 * num_pixels);
    let icon = image::Handle::from_rgba(width as u32, height as u32, rgba);

    apps_rust.push(InstalledApp::new(
      android_app.clone(),
      label,
      package_name,
      icon,
    ));
  }

  Ok(apps_rust)
}

fn _get_installed_apps_java(
  android_app: &AndroidApp,
  env: &mut Env,
) -> jni::errors::Result<Vec<InstalledApp>> {
  log_info!("Fetching installed apps via Java");

  let activity =
    unsafe { JObject::from_raw(env, android_app.activity_as_ptr() as jni::sys::jobject) };

  let apps_java = env
    .call_method(
      &activity,
      jni_str!("getAllInstalledApps"),
      jni_sig!(() -> java.util.List),
      &[],
    )?
    .into_object()?;

  let num_apps = env
    .call_method(&apps_java, jni_str!("size"), jni_sig!(() -> jint), &[])?
    .into_int()?;

  log_info!("Found {} launchable apps", num_apps);

  let mut apps_rust = Vec::<InstalledApp>::with_capacity(num_apps as usize);

  for i in 0..num_apps {
    let app = env
      .call_method(
        &apps_java,
        jni_str!("get"),
        jni_sig!((jint) -> java.lang.Object),
        &[JValue::Int(i)],
      )?
      .into_object()?;

    let label = env
      .get_field(&app, jni_str!("label"), jni_sig!(java.lang.String))?
      .into_object()?;

    let label = JString::cast_local(env, label)?.try_to_string(env)?;

    let package_name = env
      .get_field(&app, jni_str!("packageName"), jni_sig!(java.lang.String))?
      .into_object()?;

    let package_name = JString::cast_local(env, package_name)?.try_to_string(env)?;

    let icon_width = env
      .get_field(&app, jni_str!("iconWidth"), jni_sig!(jint))?
      .into_int()?;

    let icon_height = env
      .get_field(&app, jni_str!("iconHeight"), jni_sig!(jint))?
      .into_int()?;

    let icon_bytes_argb = env
      .get_field(&app, jni_str!("iconBytesARGB"), jni_sig!([int]))?
      .into_object()?;

    let icon_bytes_argb = JIntArray::cast_local(env, icon_bytes_argb)?;

    let num_pixels = (icon_width * icon_height) as usize;

    let mut packed_argb = vec![0i32; num_pixels];
    icon_bytes_argb.get_region(env, 0, &mut packed_argb)?;

    let rgba = packed_argb
      .iter()
      .flat_map(|int| {
        let [a, r, g, b] = int.to_be_bytes();

        [r, g, b, a]
      })
      .collect::<Vec<_>>();

    assert_eq!(rgba.len(), 4 * num_pixels);
    let icon = image::Handle::from_rgba(icon_width as u32, icon_height as u32, rgba);

    apps_rust.push(InstalledApp::new(
      android_app.clone(),
      label,
      package_name,
      icon,
    ));
  }

  Ok(apps_rust)
}
