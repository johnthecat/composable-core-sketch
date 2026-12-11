//! The `ProductStorage` extension point: where products' values persist.

use crate::api::local_storage::HostLocalStorageError;

/// Key/value persistence for products. Keys arrive namespaced by product. Each
/// call fails with the protocol's error, which the core passes to the product.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait ProductStorage: Send + Sync {
	/// Read the value at `key`.
	async fn read(&self, key: String) -> Result<Option<Vec<u8>>, HostLocalStorageError>;

	/// Write `value` at `key`.
	async fn write(&self, key: String, value: Vec<u8>) -> Result<(), HostLocalStorageError>;
}
