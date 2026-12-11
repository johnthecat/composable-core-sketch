//! A [`Notifier`] provider that writes each notice to the log: standard output
//! natively, the browser console on the web.

use std::sync::Arc;

use truapi::{api::notifications::HostPushNotificationError, notifier::Notifier};

uniffi::setup_scaffolding!();

// Links uniffi-bindgen-react-native's WASM runtime into this crate's npm
// package.
#[cfg(target_arch = "wasm32")]
extern crate uniffi_runtime_wasm as _;

/// The log notifier, for a host to pass to the core or wrap.
#[uniffi::export]
pub fn log_notifier() -> Arc<dyn Notifier> {
	Arc::new(LogNotifier::new(|line| {
		#[cfg(target_arch = "wasm32")]
		web_sys::console::info_1(&line.into());
		#[cfg(not(target_arch = "wasm32"))]
		println!("{line}");
	}))
}

/// Notifier that writes each notice as one log line.
pub struct LogNotifier {
	write_line: Box<dyn Fn(&str) + Send + Sync>,
}

impl LogNotifier {
	/// A notifier that hands each log line to `write_line`.
	pub fn new(write_line: impl Fn(&str) + Send + Sync + 'static) -> Self {
		Self { write_line: Box::new(write_line) }
	}
}

#[async_trait::async_trait]
impl Notifier for LogNotifier {
	async fn notify(&self, text: String) -> Result<(), HostPushNotificationError> {
		if text.trim().is_empty() {
			return Err(HostPushNotificationError::Unknown {
				reason: "a notice needs text".into(),
			});
		}
		(self.write_line)(&format!("[truapi-host-provider-notifier-log] notice: {text}"));
		Ok(())
	}
}

#[cfg(test)]
mod tests;
