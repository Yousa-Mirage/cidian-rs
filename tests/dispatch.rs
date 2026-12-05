// Each integration test compiles the shared helpers; this one needs only some.
#[allow(dead_code)]
mod support;

use std::path::Path;

use cidian::{Format, bcd, bdict, qcel, qpyd, scel};
use support::{parse_for_test, read_fixture};

const CASES: [(Format, &str, &str); 5] = [
    (Format::Scel, "scel", "象棋.scel"),
    (Format::Qcel, "qcel", "计算机科技.qcel"),
    (Format::Qpyd, "qpyd", "LOL.qpyd"),
    (Format::Bdict, "baidu", "网络用语.bdict"),
    (Format::Bcd, "baidu", "历史人物.bcd"),
];

#[test]
fn generic_parse_matches_format_specific_parsers() {
    for (format, directory, file_name) in CASES {
        let data = read_fixture(directory, file_name);
        let parser = match format {
            Format::Scel => scel::parse,
            Format::Qcel => qcel::parse,
            Format::Qpyd => qpyd::parse,
            Format::Bdict => bdict::parse,
            Format::Bcd => bcd::parse,
            other => panic!("no fixture for {other}"),
        };
        let expected = parse_for_test(file_name, &data, parser);

        match cidian::parse(&data, format) {
            Ok(dictionary) => assert_eq!(dictionary, expected, "{file_name}: parse"),
            Err(error) => panic!("failed to parse {file_name}: {error}"),
        }

        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(directory)
            .join(file_name);
        assert_eq!(
            Format::from_path(&path),
            Some(format),
            "{file_name}: format"
        );
        match cidian::parse_file(&path, format) {
            Ok(dictionary) => assert_eq!(dictionary, expected, "{file_name}: parse_file"),
            Err(error) => panic!("failed to parse {file_name}: {error}"),
        }
    }
}
