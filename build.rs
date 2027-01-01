use std::env::VarError;

fn main() {
  std::println!("cargo:rerun-if-env-changed=JAVA_IMPL");

  let java_impl = std::env::var("JAVA_IMPL");

  match java_impl.as_deref() {
    Ok("jni") | Ok("java") | Err(VarError::NotPresent) => {
      build_print::println!("JAVA_IMPL set to {:?}", java_impl.ok());
    }
    _ => panic!("JAVA_IMPL, if set, must be either \"jni\" or \"java\""),
  }
}
