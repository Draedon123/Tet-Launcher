#[macro_export]
macro_rules! log_info {
  ($($arg:tt)+) => {
    log::info!("[Tet Launcher] {}", format_args!($($arg)+))
  };
}

#[macro_export]
macro_rules! log_warn {
  ($($arg:tt)+) => {
    log::warn!("[Tet Launcher] {}", format_args!($($arg)+))
  };
}

#[macro_export]
macro_rules! log_error {
  ($($arg:tt)+) => {
    log::error!("[Tet Launcher] {}", format_args!($($arg)+))
  };
}

#[macro_export]
macro_rules! log_debug {
  ($($arg:tt)+) => {
    log::debug!("[Tet Launcher] {}", format_args!($($arg)+))
  };
}

#[macro_export]
macro_rules! log_trace {
  ($($arg:tt)+) => {
    log::trace!("[Tet Launcher] {}", format_args!($($arg)+))
  };
}
