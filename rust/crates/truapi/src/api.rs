//! The services a host serves to products, one trait per service.
//!
//! Each trait's wire id, set by `#[wire_trait(id = N)]`, and each method's, set
//! by `#[wire(id = N)]`, are permanent once released. The ids follow truapi's
//! table for the same services.
//!
//! | Id | Trait |
//! |----|-------|
//! | 2 | `Account` |
//! | 7 | `LocalStorage` |
//! | 8 | `Notifications` |
//! | 13 | `Signing` |

pub mod account;
pub mod local_storage;
pub mod notifications;
pub mod signing;

pub use account::Account;
pub use local_storage::LocalStorage;
pub use notifications::Notifications;
pub use signing::Signing;

use crate::dispatch::Method;

/// Every service a host serves to products.
pub trait ProductApi: Account + LocalStorage + Notifications + Signing {}

impl<T: Account + LocalStorage + Notifications + Signing> ProductApi for T {}

/// The method table of every service, for the core to serve `host` with.
pub fn methods<H: ProductApi + 'static>() -> Vec<Method<H>> {
	[account::methods(), local_storage::methods(), notifications::methods(), signing::methods()]
		.into_iter()
		.flatten()
		.collect()
}
