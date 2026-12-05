use std::path::Path;

use crate::cell::{self, WordExtension};
use crate::utils::{Reader, read_file, read_u32_at};
use crate::{Dictionary, Error, Format, Result};

const ENGLISH_CODE_COUNT: u32 = 26;
const HASH_CODE_INDEX: u32 = 482;
const QQ_VARIANT: [u8; 3] = [0xd2, 0x6d, 0x53];
const FORMAT: Format = Format::Qcel;

// Every word has an extension of at least four bytes; the first little-endian
// u32 is exposed as the entry weight and the rest is not interpreted.
const WORD_EXTENSION: WordExtension = WordExtension {
    minimum_len: 4,
    weight: |extension| {
        extension
            .get(..4)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    },
};

/// Lookup representation for the code identifiers used by QCEL word groups.
enum CodeTable {
    Default,
    Explicit {
        codes: cell::CodeTable,
        declared_count: u32,
    },
}

// QCEL files may omit their pinyin table. This is the default table used by
// QQ Pinyin and by rose for that layout.
const DEFAULT_CODES: [&str; 449] = [
    "a", "ai", "an", "ang", "ao", "ba", "bai", "ban", "bang", "bao", "bei", "ben", "beng", "bi",
    "bian", "biao", "bie", "bin", "bing", "bo", "bu", "ca", "cai", "can", "cang", "cao", "ce",
    "cen", "ceng", "cha", "chai", "chan", "chang", "chao", "che", "chen", "cheng", "chi", "chong",
    "chou", "chu", "chua", "chuai", "chuan", "chuang", "chui", "chun", "chuo", "ci", "cong", "cou",
    "cu", "cuan", "cui", "cun", "cuo", "da", "dai", "dan", "dang", "dao", "de", "dei", "den",
    "deng", "di", "dia", "dian", "diao", "die", "ding", "diu", "dong", "dou", "du", "duan", "dui",
    "dun", "duo", "e", "ei", "en", "eng", "er", "fa", "fan", "fang", "fei", "fen", "feng", "fiao",
    "fo", "fou", "fu", "ga", "gai", "gan", "gang", "gao", "ge", "gei", "gen", "geng", "gong",
    "gou", "gu", "gua", "guai", "guan", "guang", "gui", "gun", "guo", "ha", "hai", "han", "hang",
    "hao", "he", "hei", "hen", "heng", "hong", "hou", "hu", "hua", "huai", "huan", "huang", "hui",
    "hun", "huo", "ji", "jia", "jian", "jiang", "jiao", "jie", "jin", "jing", "jiong", "jiu", "ju",
    "juan", "jue", "jun", "ka", "kai", "kan", "kang", "kao", "ke", "kei", "ken", "keng", "kong",
    "kou", "ku", "kua", "kuai", "kuan", "kuang", "kui", "kun", "kuo", "la", "lai", "lan", "lang",
    "lao", "le", "lei", "leng", "li", "lia", "lian", "liang", "liao", "lie", "lin", "ling", "liu",
    "lo", "long", "lou", "lu", "luan", "lue", "lun", "luo", "lv", "ma", "mai", "man", "mang",
    "mao", "me", "mei", "men", "meng", "mi", "mian", "miao", "mie", "min", "ming", "miu", "mo",
    "mou", "mu", "na", "nai", "nan", "nang", "nao", "ne", "nei", "nen", "neng", "ni", "nian",
    "niang", "niao", "nie", "nin", "ning", "niu", "nong", "nou", "nu", "nuan", "nue", "nun", "nuo",
    "nv", "o", "ou", "pa", "pai", "pan", "pang", "pao", "pei", "pen", "peng", "pi", "pian", "piao",
    "pie", "pin", "ping", "po", "pou", "pu", "qi", "qia", "qian", "qiang", "qiao", "qie", "qin",
    "qing", "qiong", "qiu", "qu", "quan", "que", "qun", "ran", "rang", "rao", "re", "ren", "reng",
    "ri", "rong", "rou", "ru", "rua", "ruan", "rui", "run", "ruo", "sa", "sai", "san", "sang",
    "sao", "se", "sen", "seng", "sha", "shai", "shan", "shang", "shao", "she", "shei", "shen",
    "sheng", "shi", "shou", "shu", "shua", "shuai", "shuan", "shuang", "shui", "shun", "shuo",
    "si", "song", "sou", "su", "suan", "sui", "sun", "suo", "ta", "tai", "tan", "tang", "tao",
    "te", "tei", "teng", "ti", "tian", "tiao", "tie", "ting", "tong", "tou", "tu", "tuan", "tui",
    "tun", "tuo", "wa", "wai", "wan", "wang", "wei", "wen", "weng", "wo", "wu", "xi", "xia",
    "xian", "xiang", "xiao", "xie", "xin", "xing", "xiong", "xiu", "xu", "xuan", "xue", "xun",
    "ya", "yan", "yang", "yao", "ye", "yi", "yin", "ying", "yo", "yong", "you", "yu", "yuan",
    "yue", "yun", "za", "zai", "zan", "zang", "zao", "ze", "zei", "zen", "zeng", "zha", "zhai",
    "zhan", "zhang", "zhao", "zhe", "zhei", "zhen", "zheng", "zhi", "zhong", "zhou", "zhu", "zhua",
    "zhuai", "zhuan", "zhuang", "zhui", "zhun", "zhuo", "zi", "zong", "zou", "zu", "zuan", "zui",
    "zun", "zuo", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
    "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "0", "1", "2", "3", "4", "5", "6", "7", "8",
    "9",
];

/// Parses a QCEL dictionary from memory.
///
/// Entries are returned in source order and are not normalized, sorted, or
/// deduplicated.
///
/// # Examples
///
/// ```no_run
/// let bytes = std::fs::read("dictionary.qcel")?;
/// let dictionary = cidian::qcel::parse(&bytes)?;
///
/// for entry in dictionary.entries {
///     println!("{}\t{}", entry.word, entry.code.join(" "));
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn parse(data: &[u8]) -> Result<Dictionary> {
    cell::validate_header(data, &[*b"DCS", QQ_VARIANT], FORMAT)?;

    let metadata = cell::parse_metadata(data, FORMAT)?;
    let record_count = read_u32_at(data, cell::RECORD_COUNT_OFFSET, FORMAT)?;
    let total_words = read_u32_at(data, cell::TOTAL_WORDS_OFFSET, FORMAT)?;
    let pinyin_count = read_u32_at(data, cell::PINYIN_COUNT_OFFSET, FORMAT)?;

    let mut reader = Reader::at(data, cell::PINYIN_TABLE_OFFSET, FORMAT);
    let code_table = parse_code_table(&mut reader, pinyin_count)?;
    let entries = cell::parse_word_table(
        &mut reader,
        record_count,
        total_words,
        &WORD_EXTENSION,
        FORMAT,
        |index, offset| code_table.resolve(index, offset),
    )?;

    // QCEL files may append sections such as DELTBL after the declared main
    // word groups. These bytes are not active dictionary entries.
    Ok(Dictionary { metadata, entries })
}

/// Parses a QCEL dictionary file.
///
/// Entries are returned in source order and are not normalized, sorted, or
/// deduplicated.
///
/// # Examples
///
/// ```no_run
/// let dictionary = cidian::qcel::parse_file("dictionary.qcel")?;
/// println!("{} entries", dictionary.entries.len());
/// # Ok::<(), cidian::Error>(())
/// ```
pub fn parse_file(path: impl AsRef<Path>) -> Result<Dictionary> {
    let data = read_file(path, FORMAT)?;
    parse(&data)
}

/// Parses the optional explicit QCEL code table.
///
/// A zero count selects the static QQ code table without allocating copies of
/// its strings. Otherwise each record supplies a stored identifier and a
/// UTF-16LE code. The declared count is retained because identifiers after
/// that range may represent QCEL's implicit lowercase English alphabet.
fn parse_code_table(reader: &mut Reader<'_>, pinyin_count: u32) -> Result<CodeTable> {
    if pinyin_count == 0 {
        return Ok(CodeTable::Default);
    }

    let codes = cell::parse_code_table(reader, pinyin_count, FORMAT)?;

    Ok(CodeTable::Explicit {
        codes,
        declared_count: pinyin_count,
    })
}

impl CodeTable {
    /// Resolves one raw word-table identifier to its textual QCEL code.
    ///
    /// Explicit table entries take precedence over implicit codes. Depending
    /// on the table form, the resolver also handles QCEL's English alphabet
    /// range and the special `#` identifier before reporting an unknown index.
    fn resolve(&self, raw_index: u16, offset: usize) -> Result<String> {
        let index = u32::from(raw_index);

        match self {
            Self::Default => {
                if let Some(code) = DEFAULT_CODES.get(usize::from(raw_index)) {
                    return Ok((*code).to_owned());
                }
            }
            Self::Explicit {
                codes,
                declared_count,
            } => {
                if let Some(code) = codes.get(usize::from(raw_index)).and_then(Option::as_ref) {
                    return Ok(code.clone());
                }

                if index >= *declared_count {
                    let english_offset = index - *declared_count;
                    if english_offset < ENGLISH_CODE_COUNT {
                        return Ok(char::from(b'a' + english_offset as u8).to_string());
                    }
                }
            }
        }

        if index == HASH_CODE_INDEX {
            return Ok("#".to_owned());
        }

        Err(Error::InvalidCodeIndex {
            format: FORMAT,
            index: u64::from(index),
            offset,
        })
    }
}
