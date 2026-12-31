use iced_android::AndroidApp;
use jni::{
  Env, JValue, jni_sig, jni_str,
  objects::{JObject, JString},
  strings::JNIString,
};

use crate::{android::common::run_on_main_thread, log_error, log_info};

pub fn launch_app(android_app: &AndroidApp, package_name: &str) {
  if let Err(error) = run_on_main_thread(android_app, |env| {
    _launch_app(android_app, env, package_name)
  }) {
    log_error!("Failed to launch {package_name}: {error}");
  };
}

fn _launch_app(
  android_app: &AndroidApp,
  env: &mut Env,
  package_name: &str,
) -> jni::errors::Result<()> {
  log_info!("Launching app: {}", package_name);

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

  let package_name = JString::from_jni_str(env, JNIString::new(package_name))?;
  let package_name = JValue::Object(&JObject::from(package_name));

  let intent = env
    .call_method(
      &package_manager,
      jni_str!("getLaunchIntentForPackage"),
      jni_sig!((java.lang.String) -> android.content.Intent),
      &[package_name],
    )?
    .into_object()?;

  env.call_method(
    &activity,
    jni_str!("startActivity"),
    jni_sig!((android.content.Intent) -> void),
    &[JValue::Object(&intent)],
  )?;

  Ok(())
}
