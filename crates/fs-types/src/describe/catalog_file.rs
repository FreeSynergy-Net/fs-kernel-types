//! The registry as a file (`catalog/types.bin` of a module, ADR 0087 section 4).
//!
//! Pattern: Published Language - the file is the answer of `TypeCatalog.describe` of `types.capnp`, so install and check need
//! no running service. The bytes are canonical (Cap'n Proto canonicalization): the same registry is always the same file.
//! Which types a module owns stays in the module.

use capnp::message::{Builder, ReaderOptions};
use capnp::serialize;

use super::TypeRegistry;
use crate::types_capnp::type_catalog::describe_results;

/// The most words a catalog file may traverse when it is read (such a file is small; this bounds a damaged one).
const TRAVERSAL_LIMIT_WORDS: usize = 1 << 20;

impl TypeRegistry {
    /// The bytes of the catalog file: canonical, as one framed message.
    ///
    /// # Panics
    /// Never in practice: writing into memory does not fail.
    #[must_use]
    pub fn catalog_file(&self) -> Vec<u8> {
        let mut first = Builder::new_default();
        let root = first.init_root::<describe_results::Builder<'_>>();
        self.write(root.init_types(u32::try_from(self.len()).unwrap_or(u32::MAX)));
        let mut canonical = Builder::new_default();
        first
            .get_root_as_reader::<describe_results::Reader<'_>>()
            .and_then(|reader| canonical.set_root_canonical(reader))
            .expect("a message just written reads and canonicalizes");
        let mut out = Vec::new();
        serialize::write_message(&mut out, &canonical).expect("writing into memory does not fail");
        out
    }

    /// The registry a catalog file says, every description validated.
    ///
    /// # Errors
    /// A damaged or too large message, bytes after the message, or a description that does not validate.
    pub fn from_catalog_file(mut bytes: &[u8]) -> capnp::Result<Self> {
        let mut options = ReaderOptions::new();
        options.traversal_limit_in_words(Some(TRAVERSAL_LIMIT_WORDS));
        let message = serialize::read_message(&mut bytes, options)?;
        if !bytes.is_empty() {
            return Err(capnp::Error::failed(
                "bytes after the message of the catalog file".into(),
            ));
        }
        Self::read(
            message
                .get_root::<describe_results::Reader<'_>>()?
                .get_types()?,
        )
    }
}
