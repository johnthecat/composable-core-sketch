//! The core: serves the product protocol to each product over the extension
//! points the host passes in.
//!
//! A host builds one [`HostRuntime`] over its extension points, then asks it
//! for one [`ProductRuntime`] per product. A product runtime takes the
//! product's frames and answers through the product's `FrameSink`.
//!
//! - [`services`]: each protocol method, served over the extension points; the one place protocol
//!   payloads become extension point types and back.
//! - [`product_runtime`]: frames routed to those methods, and the calls in flight.
//!
//! The core defines its extension points in `host-extension`, so a provider
//! depends on them, never on the core.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use host_extension::{
	confirmation::UserConfirmation,
	notifier::Notifier,
	product::{FrameSink, ProductContext},
	storage::ProductStorage,
	wallet::Wallet,
};

pub use crate::product_runtime::{ProductRuntime, ProductRuntimeError};
use crate::{accounts::AccountsBus, product_runtime::Spawner, services::ProductHost};

uniffi::setup_scaffolding!();

// Links uniffi-bindgen-react-native's WASM runtime into this crate's npm
// package.
#[cfg(target_arch = "wasm32")]
extern crate uniffi_runtime_wasm as _;

mod accounts;
mod product_runtime;
mod services;

/// The host runtime: built once over the host's extension points, then
/// shared by every product.
#[derive(uniffi::Object)]
pub struct HostRuntime {
	product_storage: Arc<dyn ProductStorage>,
	user_confirmation: Arc<dyn UserConfirmation>,
	wallet: Option<Arc<dyn Wallet>>,
	notifier: Option<Arc<dyn Notifier>>,
	/// The wallet's account changes, for every product subscription.
	accounts: Arc<AccountsBus>,
	spawner: Spawner,
}

#[uniffi::export]
impl HostRuntime {
	/// A runtime over the host's extension points. Without a wallet or a
	/// notifier, the product calls that need one fail as `Unsupported`.
	#[uniffi::constructor]
	pub fn new(
		product_storage: Arc<dyn ProductStorage>,
		user_confirmation: Arc<dyn UserConfirmation>,
		wallet: Option<Arc<dyn Wallet>>,
		notifier: Option<Arc<dyn Notifier>>,
	) -> Arc<Self> {
		let spawner = product_runtime::platform_spawner();
		Self::with_spawner(product_storage, user_confirmation, wallet, notifier, spawner)
	}

	/// A runtime serving `product`, which sends its frames to `sink`.
	pub fn product_runtime(
		self: Arc<Self>,
		product: ProductContext,
		sink: Arc<dyn FrameSink>,
	) -> Arc<ProductRuntime> {
		let spawner = self.spawner.clone();
		Arc::new(ProductRuntime::new(ProductHost { runtime: self, product }, spawner, sink))
	}
}

impl HostRuntime {
	/// [`Self::new`], with product calls run on `spawner`. It hands the wallet
	/// the core's accounts listener, once.
	fn with_spawner(
		product_storage: Arc<dyn ProductStorage>,
		user_confirmation: Arc<dyn UserConfirmation>,
		wallet: Option<Arc<dyn Wallet>>,
		notifier: Option<Arc<dyn Notifier>>,
		spawner: Spawner,
	) -> Arc<Self> {
		let accounts = Arc::new(AccountsBus::default());
		if let Some(wallet) = &wallet {
			wallet.set_accounts_listener(accounts.clone());
		}
		Arc::new(Self { product_storage, user_confirmation, wallet, notifier, accounts, spawner })
	}
}

/// Locks `mutex`, ignoring poison: no lock in the core is held across code
/// that can leave its data half-written.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
	mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
