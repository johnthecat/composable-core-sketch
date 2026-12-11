//! What a host hands the core for each product it frames: the product's
//! context, and the sink the core sends the product's frames to.

/// The product a product runtime serves.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct ProductContext {
	/// Identifies the product, and scopes its storage.
	pub product_id: String,
}

/// Where a product runtime sends the frames it produces: the host's end of the
/// product's channel.
#[cfg_attr(feature = "uniffi", uniffi::export(with_foreign))]
#[async_trait::async_trait]
pub trait FrameSink: Send + Sync {
	/// Deliver one encoded frame to the product. Returns at once.
	fn emit_frame(&self, frame: Vec<u8>);
}
