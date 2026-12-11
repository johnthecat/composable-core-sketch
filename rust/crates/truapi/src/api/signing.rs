//! The [`Signing`] service and its payloads.

use parity_scale_codec::{Decode, Encode};

use crate::{Bytes32, Bytes64, CallError, wire, wire_trait};

/// Request to sign raw bytes with one of the product's accounts.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct HostSignRawRequest {
	/// Public key of the account to sign with.
	pub public_key: Bytes32,
	/// Bytes to sign, passed to the wallet as given.
	pub payload: Vec<u8>,
}

/// A raw-bytes signature.
#[derive(Debug, PartialEq, Eq, Encode, Decode)]
pub struct HostSignRawResponse {
	/// 64 signature bytes.
	pub signature: Bytes64,
}

/// Why raw bytes were not signed.
#[derive(Debug, PartialEq, Eq, Encode, Decode, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum HostSignRawError {
	/// The user declined on the device that holds the keys.
	#[error("the user declined the request")]
	Rejected,
	/// No account with the requested public key.
	#[error("no account with this public key")]
	UnknownAccount,
	/// Any other failure.
	#[error("{reason}")]
	Unknown {
		/// Human-readable reason.
		reason: String,
	},
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for HostSignRawError {
	fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
		Self::Unknown { reason: error.reason }
	}
}

/// Signing with the product's accounts.
#[wire_trait(id = 13)]
#[async_trait::async_trait]
pub trait Signing: Send + Sync {
	/// This call exists because it crosses two extension points in turn,
	/// `UserConfirmation` and then `Wallet`. A host sees the call wait on the
	/// user or fail in a provider, and the core can drop it while it waits.
	///
	/// Sign raw bytes. The user confirms each call; a refusal fails it as
	/// `Denied`.
	#[wire(id = 0)]
	async fn sign_raw(
		&self,
		request: HostSignRawRequest,
	) -> Result<HostSignRawResponse, CallError<HostSignRawError>>;
}
