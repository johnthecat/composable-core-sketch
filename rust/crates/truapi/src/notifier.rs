//! The `Notifier` extension point, the RFC's example: notices shown to the
//! user.

use crate::api::notifications::HostPushNotificationError;

/// Shows a notice to the user.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait Notifier: Send + Sync {
	/// Shows `text` and resolves once the notice is on screen. It fails with
	/// the protocol's error, which the core passes to the product.
	async fn notify(&self, text: String) -> Result<(), HostPushNotificationError>;
}
