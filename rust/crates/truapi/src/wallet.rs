//! The `Wallet` extension point: the accounts the core signs with.
//!
//! The host, this device or a paired phone holds them.

use std::sync::Arc;

use crate::{
	Bytes64,
	api::{
		account::ProductAccount,
		signing::{HostSignRawError, HostSignRawRequest},
	},
};

/// Why the wallet did not list its accounts. The protocol reports an account
/// failure as a bare reason, so the wallet declares its own error for it.
#[derive(Debug, PartialEq, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum WalletError {
	/// A failure the implementation did not declare.
	#[error("{reason}")]
	Unknown {
		/// Human-readable reason.
		reason: String,
	},
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for WalletError {
	fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
		Self::Unknown { reason: error.reason }
	}
}

/// Holds the user's accounts and signs with them, possibly on a paired phone.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait Wallet: Send + Sync {
	/// Lists the accounts the wallet holds.
	async fn accounts(&self) -> Result<Vec<ProductAccount>, WalletError>;

	/// Signs `request.payload` with `request.public_key`, resolving with the
	/// signature once the user approves.
	async fn sign(&self, request: HostSignRawRequest) -> Result<Bytes64, HostSignRawError>;

	/// Pushes every later change of the account list to `listener`. The core
	/// calls it once, when it attaches the wallet; a wallet keeps the last
	/// listener it was given.
	fn set_accounts_listener(&self, listener: Arc<dyn AccountsListener>);
}

/// Where a wallet pushes changes of its account list. The core implements it,
/// and so does host code around a wallet that wants to see the changes.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait AccountsListener: Send + Sync {
	/// The account list changed to `accounts`. Returns at once.
	fn accounts_changed(&self, accounts: Vec<ProductAccount>);
}
