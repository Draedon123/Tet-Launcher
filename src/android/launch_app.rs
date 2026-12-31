use iced_android::AndroidApp;
use jni::{
  Env, JValue, jni_sig, jni_str,
  objects::{JObject, JString},
  strings::JNIString,
};

use crate::android::common::run_on_main_thread;

pub fn launch_app(android_app: &AndroidApp, package_name: &str) {
  run_on_main_thread(android_app, |env| {
    _launch_app(android_app, env, package_name)
  })
  .unwrap()
}

fn _launch_app(
  android_app: &AndroidApp,
  env: &mut Env,
  package_name: &str,
) -> jni::errors::Result<()> {
  let activity =
    unsafe { JObject::from_raw(env, android_app.activity_as_ptr() as jni::sys::jobject) };

  log::info!("[Tet Launcher] getting pm");
  let package_manager = env
    .call_method(
      &activity,
      jni_str!("getPackageManager"),
      jni_sig!(() -> android.content.pm.PackageManager),
      &[],
    )?
    .into_object()?;

  log::info!("[Tet Launcher] getting name 1");
  let package_name = JString::from_jni_str(env, JNIString::new(package_name))?;
  log::info!("[Tet Launcher] getting name 2");
  let package_name = JValue::Object(&JObject::from(package_name));

  log::info!("[Tet Launcher] getting intent");
  let intent = env
    .call_method(
      &package_manager,
      jni_str!("getLaunchIntentForPackage"),
      jni_sig!((java.lang.String) -> android.content.Intent),
      &[package_name],
    )?
    .into_object()?;

  log::info!("[Tet Launcher] starting");
  env.call_method(
    &activity,
    jni_str!("startActivity"),
    jni_sig!((android.content.Intent) -> void),
    &[JValue::Object(&intent)],
  )?;

  Ok(())
}
