//! One product's runtime: each frame routed by its wire pair to the method
//! that serves it, and the calls in flight.
//!
//! The method table is the protocol's (`protocol::api::methods`, written by
//! `#[wire_trait]`). Each call runs on the spawner until it finishes or the
//! product stops it, and dropping the runtime drops every call. A frame no
//! method serves is dropped.

use core::pin::pin;
use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
};

use futures::{
	StreamExt,
	channel::oneshot,
	future::{BoxFuture, select},
};
use host_extension::product::FrameSink;
use parity_scale_codec::{Decode, Encode};
use protocol::{
	dispatch::{Handler, MethodIds, SubscriptionOutput},
	frame::{
		MESSAGE_TYPE_INTERRUPT, MESSAGE_TYPE_REQUEST, MESSAGE_TYPE_RESPONSE, MESSAGE_TYPE_STOP,
		ProtocolMessage, encode_clean_interrupt,
	},
};

use crate::{lock, services::ProductHost};

/// Runs a call.
pub type Spawner = Arc<dyn Fn(BoxFuture<'static, ()>) + Send + Sync>;

/// The platform's spawner: `spawn_local` on the web, and natively one
/// executor thread every host runtime shares, as truapi's bridge executor.
/// Calls run in the order they are spawned or woken.
pub fn platform_spawner() -> Spawner {
	#[cfg(target_arch = "wasm32")]
	return Arc::new(|call: BoxFuture<'static, ()>| wasm_bindgen_futures::spawn_local(call));
	#[cfg(not(target_arch = "wasm32"))]
	{
		static EXECUTOR: std::sync::LazyLock<futures::executor::ThreadPool> =
			std::sync::LazyLock::new(|| {
				futures::executor::ThreadPool::builder()
					.pool_size(1)
					.name_prefix("host-runtime-")
					.create()
					.expect("the host runtime's executor thread starts")
			});
		let executor: &'static futures::executor::ThreadPool = &EXECUTOR;
		Arc::new(move |call: BoxFuture<'static, ()>| executor.spawn_ok(call))
	}
}

/// One product's connection: takes its frames and answers through its sink.
#[derive(uniffi::Object)]
pub struct ProductRuntime {
	methods: HashMap<MethodIds, Handler<ProductHost>>,
	host: Arc<ProductHost>,
	sink: Arc<dyn FrameSink>,
	spawner: Spawner,
	/// The stop sender of each call in flight, by request id. Dropping a
	/// sender ends its call, which drops what the call awaits.
	stops: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

#[uniffi::export]
impl ProductRuntime {
	/// Start serving one frame from the product. Answers go to the sink later.
	/// Dropping the runtime drops every call still in flight.
	pub fn receive_frame(&self, frame: Vec<u8>) -> Result<(), ProductRuntimeError> {
		let message = ProtocolMessage::decode(&mut frame.as_slice())
			.map_err(|error| ProductRuntimeError::InvalidFrame { reason: error.to_string() })?;
		self.receive(message);
		Ok(())
	}
}

impl ProductRuntime {
	/// Serves every protocol method with `host`, running calls on `spawner`
	/// and sending what they produce to `sink`.
	pub fn new(host: ProductHost, spawner: Spawner, sink: Arc<dyn FrameSink>) -> Self {
		let methods = protocol::api::methods()
			.into_iter()
			.map(|method| (method.ids, method.handler))
			.collect();
		Self { methods, host: Arc::new(host), sink, spawner, stops: Mutex::default() }
	}

	fn receive(&self, message: ProtocolMessage) {
		let ProtocolMessage { request_id, ids, message_type, value } = message;
		let reply = Reply { request_id: request_id.clone(), ids, sink: self.sink.clone() };
		match (self.methods.get(&ids), message_type) {
			(Some(Handler::Request(handler)), MESSAGE_TYPE_REQUEST) => {
				let call = handler(self.host.clone(), value);
				self.run(request_id, async move {
					reply.send(MESSAGE_TYPE_RESPONSE, call.await);
				});
			},
			(Some(Handler::Subscription(handler)), MESSAGE_TYPE_REQUEST) => {
				let start = handler(self.host.clone(), value);
				self.run(request_id, async move {
					let mut stream = start.await;
					while let Some(output) = stream.next().await {
						match output {
							SubscriptionOutput::Item(item) => {
								reply.send(MESSAGE_TYPE_RESPONSE, item)
							},
							SubscriptionOutput::Interrupt(interrupt) => {
								return reply.send(MESSAGE_TYPE_INTERRUPT, interrupt);
							},
						}
					}
					reply.send(MESSAGE_TYPE_INTERRUPT, encode_clean_interrupt());
				});
			},
			(Some(Handler::Subscription(_)), MESSAGE_TYPE_STOP) => {
				lock(&self.stops).remove(&request_id);
			},
			_ => {},
		}
	}

	/// Run `call` on the spawner until it finishes or its stop sender is
	/// dropped.
	fn run(&self, request_id: String, call: impl Future<Output = ()> + Send + 'static) {
		let (stop, stopped) = oneshot::channel();
		{
			let mut stops = lock(&self.stops);
			// A finished call dropped its receiver, so its sender is cancelled.
			stops.retain(|_, stop| !stop.is_canceled());
			stops.insert(request_id, stop);
		}
		(self.spawner)(Box::pin(async move {
			select(stopped, pin!(call)).await;
		}));
	}
}

/// Why a product runtime refused a frame.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ProductRuntimeError {
	/// The bytes are not a frame.
	#[error("invalid frame: {reason}")]
	InvalidFrame {
		/// Why they did not decode.
		reason: String,
	},
}

/// Where one call's frames go.
struct Reply {
	request_id: String,
	ids: MethodIds,
	sink: Arc<dyn FrameSink>,
}

impl Reply {
	fn send(&self, message_type: u8, value: Vec<u8>) {
		let frame = ProtocolMessage {
			request_id: self.request_id.clone(),
			ids: self.ids,
			message_type,
			value,
		};
		self.sink.emit_frame(frame.encode());
	}
}
