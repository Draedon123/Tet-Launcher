use iced_android::AndroidApp;
use jni::{
  Env, JValue, jni_sig, jni_str,
  objects::{JObject, JString},
};

use crate::{android::common::run_on_main_thread, installed_app::InstalledApp, log_info};

pub fn get_installed_apps(android_app: &AndroidApp) -> Vec<InstalledApp> {
  run_on_main_thread(android_app, |env| _get_installed_apps(android_app, env)).unwrap()
}

// TODO: rewrite in Java
fn _get_installed_apps(
  android_app: &AndroidApp,
  env: &mut Env,
) -> jni::errors::Result<Vec<InstalledApp>> {
  log_info!("Fetching installed apps");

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

    log_info!("Found launchable app: {} ({})", label, package_name);

    apps_rust.push(InstalledApp::new(android_app.clone(), label, package_name));
  }

  Ok(apps_rust)
}
