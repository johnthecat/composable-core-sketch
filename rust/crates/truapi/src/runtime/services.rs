//! Each protocol method, served to one product over the host's extension
//! points.

use core::future;
use std::sync::Arc;

use futures::{StreamExt, stream};

use super::HostRuntime;
use crate::{
	CallError, Subscription,
	api::{
		Account, LocalStorage, Notifications, Signing,
		account::{GenericError, HostAccountAccountsSubscribeItem, HostAccountGetAccountsResponse},
		local_storage::{
			HostLocalStorageError, HostLocalStorageReadRequest, HostLocalStorageReadResponse,
			HostLocalStorageWriteRequest,
		},
		notifications::{HostPushNotificationError, HostPushNotificationRequest},
		signing::{HostSignRawError, HostSignRawRequest, HostSignRawResponse},
	},
	confirmation::UserConfirmationReview,
	notifier::Notifier,
	product::ProductContext,
	wallet::{Wallet, WalletError},
};

/// Serves the protocol to one product.
pub struct ProductHost {
	/// The runtime whose extension points serve it.
	pub runtime: Arc<HostRuntime>,
	/// The product served.
	pub product: ProductContext,
}

impl ProductHost {
	/// The wallet, or `Unsupported` when the host passed none.
	fn wallet<D>(&self) -> Result<&dyn Wallet, CallError<D>> {
		self.runtime.wallet.as_deref().ok_or(CallError::Unsupported)
	}

	/// The notifier, or `Unsupported` when the host passed none.
	fn notifier<D>(&self) -> Result<&dyn Notifier, CallError<D>> {
		self.runtime.notifier.as_deref().ok_or(CallError::Unsupported)
	}

	/// `key` in the product's own storage namespace.
	fn storage_key(&self, key: &str) -> String {
		format!("{}/{key}", self.product.product_id)
	}
}

/// A wallet failure, as the account methods report it.
fn account_error(error: WalletError) -> CallError<GenericError> {
	CallError::Domain(GenericError { reason: error.to_string() })
}

#[async_trait::async_trait]
impl Account for ProductHost {
	async fn get_accounts(
		&self,
	) -> Result<HostAccountGetAccountsResponse, CallError<GenericError>> {
		let accounts = self.wallet()?.accounts().await.map_err(account_error)?;
		Ok(HostAccountGetAccountsResponse { accounts })
	}

	async fn accounts_subscribe(
		&self,
	) -> Subscription<HostAccountAccountsSubscribeItem, CallError<GenericError>> {
		let wallet = match self.wallet() {
			Ok(wallet) => wallet,
			Err(error) => return Subscription::interrupted(error),
		};
		// Follow the pushes before reading, so no change falls between.
		let changes = self.runtime.accounts.subscribe();
		let current = match wallet.accounts().await {
			Ok(current) => current,
			Err(error) => return Subscription::interrupted(account_error(error)),
		};
		let mut last = None;
		Subscription::new(stream::once(future::ready(current)).chain(changes).filter_map(
			move |accounts| {
				if last.as_ref() == Some(&accounts) {
					return future::ready(None);
				}
				last = Some(accounts.clone());
				future::ready(Some(Ok(HostAccountAccountsSubscribeItem { accounts })))
			},
		))
	}
}

#[async_trait::async_trait]
impl Signing for ProductHost {
	async fn sign_raw(
		&self,
		request: HostSignRawRequest,
	) -> Result<HostSignRawResponse, CallError<HostSignRawError>> {
		let wallet = self.wallet()?;
		let accounts = wallet.accounts().await.map_err(|WalletError::Unknown { reason }| {
			CallError::Domain(HostSignRawError::Unknown { reason })
		})?;
		if !accounts.iter().any(|account| account.public_key == request.public_key) {
			return Err(CallError::Domain(HostSignRawError::UnknownAccount));
		}
		let review = UserConfirmationReview::SignRaw {
			product_id: self.product.product_id.clone(),
			public_key: request.public_key,
			payload: request.payload.clone(),
		};
		let confirmed = self
			.runtime
			.user_confirmation
			.confirm_user_action(review)
			.await
			.map_err(|error| CallError::HostFailure { reason: error.to_string() })?;
		if !confirmed {
			return Err(CallError::Denied);
		}
		let signature = wallet.sign(request).await.map_err(CallError::Domain)?;
		Ok(HostSignRawResponse { signature })
	}
}

#[async_trait::async_trait]
impl LocalStorage for ProductHost {
	async fn read(
		&self,
		HostLocalStorageReadRequest { key }: HostLocalStorageReadRequest,
	) -> Result<HostLocalStorageReadResponse, CallError<HostLocalStorageError>> {
		let value = self
			.runtime
			.product_storage
			.read(self.storage_key(&key))
			.await
			.map_err(CallError::Domain)?;
		Ok(HostLocalStorageReadResponse { value })
	}

	async fn write(
		&self,
		HostLocalStorageWriteRequest { key, value }: HostLocalStorageWriteRequest,
	) -> Result<(), CallError<HostLocalStorageError>> {
		self.runtime
			.product_storage
			.write(self.storage_key(&key), value)
			.await
			.map_err(CallError::Domain)
	}
}

#[async_trait::async_trait]
impl Notifications for ProductHost {
	async fn push_notification(
		&self,
		HostPushNotificationRequest { text }: HostPushNotificationRequest,
	) -> Result<(), CallError<HostPushNotificationError>> {
		self.notifier()?.notify(text).await.map_err(CallError::Domain)
	}
}
