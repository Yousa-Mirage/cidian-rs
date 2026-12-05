//! Container layout shared by SCEL and QCEL cell dictionaries.
//!
//! Both formats use the same header, metadata fields, pinyin table, and word
//! groups. They differ in accepted variant markers, how unknown code indices
//! are resolved, and how word extensions carry a weight.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::utils::{Reader, decode_fixed_utf16, ensure_even, slice_at, validate_count};
use crate::{Entry, Error, Format, Metadata, Result};

const HEADER_LEN: usize = 12;
const MAGIC: [u8; 4] = [0x40, 0x15, 0x00, 0x00];
const VERSION: [u8; 5] = [0x01, 0x01, 0x00, 0x00, 0x00];
pub(crate) const RECORD_COUNT_OFFSET: usize = 0x120;
pub(crate) const TOTAL_WORDS_OFFSET: usize = 0x124;
const NAME_RANGE: Range<usize> = 0x130..0x338;
const CATEGORY_RANGE: Range<usize> = 0x338..0x540;
const DESCRIPTION_RANGE: Range<usize> = 0x540..0x0d40;
const EXAMPLE_RANGE: Range<usize> = 0x0d40..0x1540;
pub(crate) const PINYIN_COUNT_OFFSET: usize = 0x1540;
pub(crate) const PINYIN_TABLE_OFFSET: usize = 0x1544;

/// Code strings indexed by their stored identifiers.
pub(crate) type CodeTable = Vec<Option<String>>;

/// Format-specific rules for the extension that follows each word.
pub(crate) struct WordExtension {
    /// Smallest extension length accepted by the format.
    pub(crate) minimum_len: usize,
    /// Extracts the optional weight from a complete extension.
    pub(crate) weight: fn(&[u8]) -> Option<u32>,
}

/// Validates the fixed header before any format-specific offsets are read.
///
/// The header contains the shared magic, one of the format's variant markers,
/// and a five-byte version marker. Unsupported values are reported with the
/// corresponding structured error.
pub(crate) fn validate_header(data: &[u8], variants: &[[u8; 3]], format: Format) -> Result<()> {
    let header = slice_at(data, 0, HEADER_LEN, format)?;

    let magic = [header[0], header[1], header[2], header[3]];
    if magic != MAGIC {
        return Err(Error::InvalidMagic {
            format,
            found: magic.to_vec(),
        });
    }

    let variant = [header[4], header[5], header[6]];
    if !variants.contains(&variant) {
        return Err(Error::UnsupportedVariant {
            format,
            found: variant.to_vec(),
        });
    }

    let version = [header[7], header[8], header[9], header[10], header[11]];
    if version != VERSION {
        return Err(Error::UnsupportedVersion {
            format,
            found: version.to_vec(),
        });
    }

    Ok(())
}

/// Parses the fixed-width metadata fields at the beginning of the file.
///
/// Empty fields become `None`. The example field has no common model field,
/// so it is retained in `Metadata::extra`.
pub(crate) fn parse_metadata(data: &[u8], format: Format) -> Result<Metadata> {
    let name = decode_fixed_utf16(data, NAME_RANGE, "dictionary name", format)?;
    let category = decode_fixed_utf16(data, CATEGORY_RANGE, "dictionary category", format)?;
    let description =
        decode_fixed_utf16(data, DESCRIPTION_RANGE, "dictionary description", format)?;
    let example = decode_fixed_utf16(data, EXAMPLE_RANGE, "dictionary example", format)?;

    let mut extra = BTreeMap::new();
    if let Some(example) = example {
        extra.insert("example".to_owned(), example);
    }

    Ok(Metadata {
        name,
        category,
        description,
        extra,
    })
}

/// Parses the variable-length pinyin table and indexes entries by their
/// stored identifier. The identifiers are not assumed to be contiguous.
pub(crate) fn parse_code_table(
    reader: &mut Reader<'_>,
    count: u32,
    format: Format,
) -> Result<CodeTable> {
    // Every pinyin record needs at least an index and a byte length.
    validate_count(
        "pinyin table",
        u64::from(count),
        reader.remaining() / 4,
        format,
    )?;

    let mut code_table = vec![None; count as usize];

    for _ in 0..count {
        let index = reader.read_u16()?;
        let byte_len = reader.read_u16()? as usize;
        let text = reader.read_utf16(byte_len, "pinyin table entry")?;
        let table_index = usize::from(index);

        if table_index >= code_table.len() {
            code_table.resize_with(table_index + 1, || None);
        }

        if code_table[table_index].replace(text).is_some() {
            return Err(Error::DuplicateCodeIndex {
                format,
                index: u64::from(index),
            });
        }
    }

    Ok(code_table)
}

/// Parses the main word table into the common [`Entry`] model.
///
/// Each group contains one code sequence followed by one or more words that
/// share that sequence. The declared group and total-word counts are both
/// validated while parsing. `resolve` maps a stored code index and its byte
/// offset to the code text.
pub(crate) fn parse_word_table(
    reader: &mut Reader<'_>,
    record_count: u32,
    total_words: u32,
    extension: &WordExtension,
    format: Format,
    resolve: impl Fn(u16, usize) -> Result<String>,
) -> Result<Vec<Entry>> {
    // Each group starts with word_count and pinyin_bytes_len.
    validate_count(
        "word group",
        u64::from(record_count),
        reader.remaining() / 4,
        format,
    )?;

    // Every word needs at least its length and extension-length fields, which
    // caps a forged total_words before it can drive the reservation.
    let mut entries = Vec::with_capacity((total_words as usize).min(reader.remaining() / 4));

    for _ in 0..record_count {
        let word_count = reader.read_u16()?;
        let pinyin_byte_len = reader.read_u16()? as usize;
        ensure_even("pinyin indices", reader.position(), pinyin_byte_len, format)?;

        let indices_offset = reader.position();
        let indices = reader.read_bytes(pinyin_byte_len)?;
        // Collecting Results loses the length hint, so reserve the known count.
        let mut codes = Vec::with_capacity(indices.len() / 2);
        for (index_position, pair) in indices.chunks_exact(2).enumerate() {
            let index = u16::from_le_bytes([pair[0], pair[1]]);
            codes.push(resolve(index, indices_offset + index_position * 2)?);
        }

        for word_index in 0..word_count {
            let word_byte_len = reader.read_u16()? as usize;
            let word = reader.read_utf16(word_byte_len, "dictionary word")?;

            let extension_offset = reader.position();
            let extension_len = reader.read_u16()? as usize;
            if extension_len < extension.minimum_len {
                return Err(Error::InvalidExtensionLength {
                    format,
                    field: "word extension",
                    offset: extension_offset,
                    length: extension_len,
                    minimum: extension.minimum_len,
                });
            }

            let weight = (extension.weight)(reader.read_bytes(extension_len)?);
            // All words in a group share the same code. Move it into the last
            // word instead of cloning data that would immediately be dropped.
            let code = if word_index + 1 == word_count {
                std::mem::take(&mut codes)
            } else {
                codes.clone()
            };

            entries.push(Entry { word, code, weight });
        }
    }

    if entries.len() != total_words as usize {
        return Err(Error::CountMismatch {
            format,
            field: "word",
            expected: u64::from(total_words),
            actual: entries.len() as u64,
        });
    }

    Ok(entries)
}
