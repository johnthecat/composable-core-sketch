//! The `Wallet` extension point: the accounts the core signs with.
//!
//! The host, this device or a paired phone holds them.

use std::sync::Arc;

use host_extension_macros::{extension_error, extension_point};

use crate::{Bytes32, Bytes64};

/// An account the wallet holds.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WalletAccount {
	/// 32-byte public key that identifies the account.
	pub public_key: Bytes32,
	/// Name the user gave the account.
	pub name: String,
}

/// A request to sign `payload` with the account `public_key`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SignRequest {
	/// Public key of the account to sign with.
	pub public_key: Bytes32,
	/// Bytes to sign.
	pub payload: Vec<u8>,
}

/// Why the wallet did not answer a request.
#[extension_error]
#[derive(PartialEq)]
pub enum WalletError {
	/// The user declined the request.
	#[error("the user declined the request")]
	Rejected,
	/// The wallet holds no account with the requested public key.
	#[error("the wallet holds no account with this public key")]
	UnknownAccount,
}

/// Holds the user's accounts and signs with them, possibly on a paired phone.
#[extension_point]
pub trait Wallet: Send + Sync {
	/// Lists the accounts the wallet holds.
	async fn accounts(&self) -> Result<Vec<WalletAccount>, WalletError>;

	/// Signs `request.payload` with `request.public_key`, resolving with the
	/// signature once the user approves.
	async fn sign(&self, request: SignRequest) -> Result<Bytes64, WalletError>;

	/// Pushes every later change of the account list to `listener`. The core
	/// calls it once, when it attaches the wallet; a wallet keeps the last
	/// listener it was given.
	fn set_accounts_listener(&self, listener: Arc<dyn AccountsListener>);
}

/// Where a wallet pushes changes of its account list. The core implements it,
/// and so does host code around a wallet that wants to see the changes.
#[extension_point]
pub trait AccountsListener: Send + Sync {
	/// The account list changed to `accounts`. Returns at once.
	fn accounts_changed(&self, accounts: Vec<WalletAccount>);
}

#[cfg(test)]
mod tests;
