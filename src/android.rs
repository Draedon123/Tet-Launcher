use jni::{
  JavaVM, jni_sig, jni_str,
  objects::{JObject, JString, JValue},
};

#[derive(Debug, Clone)]
pub struct InstalledApp {
  pub label: String,
  pub package_name: String,
}

pub fn get_installed_apps(
  android_app: &iced_android::AndroidApp,
) -> jni::errors::Result<Vec<InstalledApp>> {
  let vm = unsafe { JavaVM::from_raw(android_app.vm_as_ptr().cast()) };

  vm.attach_current_thread(|env| {
    let activity =
      unsafe { JObject::from_raw(env, android_app.activity_as_ptr() as jni::sys::jobject) };

    let pm = env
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
        &pm,
        jni_str!("queryIntentActivities"),
        jni_sig!((android.content.Intent, jint) -> java.util.List),
        &[JValue::Object(&intent), JValue::Int(0)],
      )?
      .into_object()?;

    let num_apps = env
      .call_method(&apps_java, jni_str!("size"), jni_sig!(() -> jint), &[])?
      .into_int()?;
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
          &[JValue::Object(&pm)],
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

      apps_rust.push(InstalledApp {
        label,
        package_name,
      });
    }

    Ok(apps_rust)
  })
}
