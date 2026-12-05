//! Parsers for Chinese input-method dictionary formats.
//!
//! `cidian-rs` converts source-specific dictionary files into a
//! small common data model. It deliberately does not normalize entries or
//! export them to another dictionary format.

#![deny(warnings)]
#![deny(dead_code)]
#![deny(missing_docs)]

use std::path::Path;

mod baidu;
mod cell;
mod error;
mod format;
mod model;
mod utils;

pub mod qcel;
pub mod qpyd;
pub mod scel;

pub use baidu::{bcd, bdict};
pub use error::{Error, Result};
pub use format::{Format, ParseFormatError};
pub use model::{Dictionary, Entry, Metadata};

/// Parses a dictionary of the given format from memory.
///
/// This dispatches to the format-specific `parse` function, such as
/// [`scel::parse`].
///
/// # Examples
///
/// ```no_run
/// use cidian::Format;
///
/// let bytes = std::fs::read("dictionary.scel")?;
/// let dictionary = cidian::parse(&bytes, Format::Scel)?;
/// println!("{} entries", dictionary.entries.len());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn parse(data: &[u8], format: Format) -> Result<Dictionary> {
    match format {
        Format::Bcd => bcd::parse(data),
        Format::Bdict => bdict::parse(data),
        Format::Qpyd => qpyd::parse(data),
        Format::Qcel => qcel::parse(data),
        Format::Scel => scel::parse(data),
    }
}

/// Parses a dictionary file of the given format.
///
/// This dispatches to the format-specific `parse_file` function, such as
/// [`scel::parse_file`]. Use [`Format::from_path`] to infer the format from
/// the file extension.
///
/// # Examples
///
/// ```no_run
/// use cidian::Format;
///
/// let path = "dictionary.scel";
/// let format = Format::from_path(path).ok_or("unknown dictionary format")?;
/// let dictionary = cidian::parse_file(path, format)?;
/// println!("{} entries", dictionary.entries.len());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn parse_file(path: impl AsRef<Path>, format: Format) -> Result<Dictionary> {
    match format {
        Format::Bcd => bcd::parse_file(path),
        Format::Bdict => bdict::parse_file(path),
        Format::Qpyd => qpyd::parse_file(path),
        Format::Qcel => qcel::parse_file(path),
        Format::Scel => scel::parse_file(path),
    }
}
