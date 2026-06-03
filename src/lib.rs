#![cfg_attr(test, feature(generic_const_exprs, min_adt_const_params))]
mod de;
mod error;
mod ser;
pub(crate) mod serde;
pub use de::{Deserializer, from_bytes};
pub use error::{Error, Result};
pub use ser::{Serializer, to_bytes};
