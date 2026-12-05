use std::path::Path;

use crate::cell::{self, WordExtension};
use crate::utils::{Reader, read_file, read_u32_at, slice_at};
use crate::{Dictionary, Error, Format, Result};

const PINYIN_HEADER_LEN: usize = 4;
const ENGLISH_CODE_COUNT: u16 = 26;
const FORMAT: Format = Format::Scel;

// The first extension value is exposed as the optional source weight. The
// remaining extension bytes are format-specific.
const WORD_EXTENSION: WordExtension = WordExtension {
    minimum_len: 0,
    weight: |extension| {
        extension
            .get(..2)
            .map(|bytes| u32::from(u16::from_le_bytes([bytes[0], bytes[1]])))
    },
};

/// Parses a SCEL dictionary from memory.
///
/// Entries are returned in source order and are not normalized, sorted, or
/// deduplicated.
///
/// # Examples
///
/// ```no_run
/// let bytes = std::fs::read("dictionary.scel")?;
/// let dictionary = cidian::scel::parse(&bytes)?;
///
/// for entry in dictionary.entries {
///     println!("{}\t{}", entry.word, entry.code.join(" "));
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn parse(data: &[u8]) -> Result<Dictionary> {
    cell::validate_header(data, &[*b"DCS", *b"ECS"], FORMAT)?;

    let metadata = cell::parse_metadata(data, FORMAT)?;

    let record_count = read_u32_at(data, cell::RECORD_COUNT_OFFSET, FORMAT)?;
    let total_words = read_u32_at(data, cell::TOTAL_WORDS_OFFSET, FORMAT)?;
    let pinyin_count = read_pinyin_count(data)?;

    let mut reader = Reader::at(data, cell::PINYIN_TABLE_OFFSET, FORMAT);
    let code_table = cell::parse_code_table(&mut reader, u32::from(pinyin_count), FORMAT)?;
    let entries = cell::parse_word_table(
        &mut reader,
        record_count,
        total_words,
        &WORD_EXTENSION,
        FORMAT,
        |index, offset| resolve_code_index(&code_table, pinyin_count, index, offset),
    )?;

    // SCEL files may contain trailing sections such as DELTBL. The main table
    // is complete once record_count groups have been read, so trailing bytes
    // must never be interpreted as additional word groups.
    Ok(Dictionary { metadata, entries })
}

/// Parses a SCEL dictionary from a SCEL dictionary file.
///
/// Entries are returned in source order and are not normalized, sorted, or
/// deduplicated.
///
/// # Examples
///
/// ```no_run
/// let dictionary = cidian::scel::parse_file("dictionary.scel")?;
/// println!("{} entries", dictionary.entries.len());
/// # Ok::<(), cidian::Error>(())
/// ```
pub fn parse_file(path: impl AsRef<Path>) -> Result<Dictionary> {
    let data = read_file(path, FORMAT)?;
    parse(&data)
}

/// Resolves a word-table code index through the pinyin table or SCEL's
/// implicit lowercase English alphabet that immediately follows it.
fn resolve_code_index(
    code_table: &cell::CodeTable,
    pinyin_count: u16,
    index: u16,
    offset: usize,
) -> Result<String> {
    if let Some(code) = code_table.get(usize::from(index)).and_then(Option::as_ref) {
        return Ok(code.clone());
    }

    // Some SCEL dictionaries omit Latin letters from the pinyin table and
    // encode a-z as the 26 indices immediately following the table count.
    // This follows SCEL's standard layout, where the declared count is also
    // the base index of the implicit alphabet. Explicit table entries still
    // take precedence so their stored identifiers are preserved.
    if pinyin_count != 0 {
        if let Some(english_offset) = index.checked_sub(pinyin_count) {
            if english_offset < ENGLISH_CODE_COUNT {
                return Ok(char::from(b'a' + english_offset as u8).to_string());
            }
        }
    }

    Err(Error::InvalidCodeIndex {
        format: FORMAT,
        index: u64::from(index),
        offset,
    })
}

/// Reads the pinyin-table count while validating its complete header.
///
/// The four-byte area at `0x1540` contains a little-endian `u16` count followed
/// by an undocumented `u16`. Only the count controls parsing, but validating
/// the complete area guarantees that the table reader can start at `0x1544`.
fn read_pinyin_count(data: &[u8]) -> Result<u16> {
    let bytes = slice_at(data, cell::PINYIN_COUNT_OFFSET, PINYIN_HEADER_LEN, FORMAT)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}
