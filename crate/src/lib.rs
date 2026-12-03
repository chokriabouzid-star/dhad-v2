//! dhad-v2 — نواة DHAD V2 بعد K1-أ′ وK1-ب:
//! سجل Base ID، الذرّة (8 بايت LE)، المُحقِّق الكامل I01–I26،
//! CoreHash V2 وPhoneticHash V2.
//! خارج النطاق: UTF-8، SkeletonHash، القنوات، Mode B، CLI.

pub mod atom;
pub mod error;
pub mod hash;
pub mod registry;
pub mod validate;

pub use atom::{Atom, serialize_stream};
pub use error::{DhadError, Rejected};
pub use hash::{core_hash_v2, phonetic_hash_v2};
pub use validate::{MAX_ATOMS, validate_atom, validate_stream};
