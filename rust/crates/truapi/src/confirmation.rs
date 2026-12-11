//! The `UserConfirmation` extension point: the host asks the user before the
//! core goes on.

use crate::Bytes32;

/// What the host asks the user to confirm.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum UserConfirmationReview {
	/// A product asks to sign raw bytes.
	SignRaw {
		/// The product asking.
		product_id: String,
		/// Public key of the account to sign with.
		public_key: Bytes32,
		/// The bytes to sign, as the product sent them.
		payload: Vec<u8>,
	},
}

/// Why the host could not ask the user.
#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
pub enum UserConfirmationError {
	/// A failure the implementation did not declare.
	#[error("{reason}")]
	Unknown {
		/// Human-readable reason.
		reason: String,
	},
}

#[cfg(feature = "uniffi")]
impl From<uniffi::UnexpectedUniFFICallbackError> for UserConfirmationError {
	fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
		Self::Unknown { reason: error.reason }
	}
}

/// Asks the user to confirm what a product asked for.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait UserConfirmation: Send + Sync {
	/// Show `review` and resolve with whether the user confirmed it.
	async fn confirm_user_action(
		&self,
		review: UserConfirmationReview,
	) -> Result<bool, UserConfirmationError>;
}
