use iced_android::AndroidApp;
use jni::{Env, JavaVM};

pub fn run_on_main_thread<F, T, E>(android_app: &AndroidApp, function: F) -> Result<T, E>
where
  F: FnOnce(&AndroidApp, &mut Env) -> Result<T, E>,
  E: From<jni::errors::Error>,
{
  let vm = unsafe { JavaVM::from_raw(android_app.vm_as_ptr().cast()) };
  vm.attach_current_thread(|env| function(android_app, env))
}
