// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: see CLEANROOM_PROVENANCE.md. Each module cites the public documents
// it follows. This is a translation of the Python package, not of a vendor runtime.

#![deny(unsafe_code)]

pub mod array;
pub mod catalog;
pub mod diffutil;
pub mod error;
#[cfg(feature = "gdbm")]
pub mod gdbm_ffi;
pub mod ipostscr;
pub mod kautocolor;
pub mod kcat;
pub mod kgdbm;
pub mod kgeneric;
pub mod kgenman;
pub mod kgenwhatis;
pub mod kmsquish;
pub mod mkproto;
pub mod toolbox;

pub use error::{Error, Result};

pub const VERSION: &str = "0.1.0";

pub use catalog::TOOLS;
