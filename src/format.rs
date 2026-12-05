use std::fmt;
use std::path::Path;
use std::str::FromStr;

/// A dictionary format understood by `cidian-rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Format {
    /// Baidu mobile category dictionary (`.bcd`).
    Bcd,
    /// Baidu desktop category dictionary (`.bdict`).
    Bdict,
    /// QQ Pinyin category dictionary (`.qpyd`).
    Qpyd,
    /// QQ Pinyin Cell Dictionary (`.qcel`).
    Qcel,
    /// Sogou Cell Dictionary (`.scel`).
    Scel,
}

impl Format {
    /// Every supported format.
    pub const ALL: [Self; 5] = [Self::Scel, Self::Qcel, Self::Qpyd, Self::Bdict, Self::Bcd];

    /// Returns the lowercase identifier, which is also the usual file extension.
    ///
    /// ```
    /// assert_eq!(cidian::Format::Scel.as_str(), "scel");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bcd => "bcd",
            Self::Bdict => "bdict",
            Self::Qpyd => "qpyd",
            Self::Qcel => "qcel",
            Self::Scel => "scel",
        }
    }

    /// Infers a format from a path's extension, ignoring ASCII case.
    ///
    /// Returns `None` when the path has no extension or the extension is not
    /// a supported format. The file contents are not inspected.
    ///
    /// ```
    /// use cidian::Format;
    ///
    /// assert_eq!(Format::from_path("词库.SCEL"), Some(Format::Scel));
    /// assert_eq!(Format::from_path("词库.txt"), None);
    /// ```
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        path.as_ref().extension()?.to_str()?.parse().ok()
    }
}

impl fmt::Display for Format {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bcd => formatter.write_str("BCD"),
            Self::Bdict => formatter.write_str("BDICT"),
            Self::Qpyd => formatter.write_str("QPYD"),
            Self::Qcel => formatter.write_str("QCEL"),
            Self::Scel => formatter.write_str("SCEL"),
        }
    }
}

impl FromStr for Format {
    type Err = ParseFormatError;

    /// Parses a format identifier, ignoring ASCII case and one leading dot.
    ///
    /// ```
    /// use cidian::Format;
    ///
    /// assert_eq!(".QCEL".parse::<Format>(), Ok(Format::Qcel));
    /// assert!("txt".parse::<Format>().is_err());
    /// ```
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let name = value.strip_prefix('.').unwrap_or(value);

        Self::ALL
            .into_iter()
            .find(|format| format.as_str().eq_ignore_ascii_case(name))
            .ok_or_else(|| ParseFormatError {
                value: value.to_owned(),
            })
    }
}

/// The error returned when a string is not a supported [`Format`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unsupported dictionary format `{value}`")]
pub struct ParseFormatError {
    value: String,
}

impl ParseFormatError {
    /// Returns the rejected input.
    pub fn value(&self) -> &str {
        &self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_round_trip() {
        for format in Format::ALL {
            assert_eq!(format.as_str().parse(), Ok(format));
            assert_eq!(format.to_string().parse(), Ok(format));
        }
    }

    #[test]
    fn parsing_ignores_case_and_one_leading_dot() {
        assert_eq!("BdIcT".parse(), Ok(Format::Bdict));
        assert_eq!(".bcd".parse(), Ok(Format::Bcd));
        assert!("..bcd".parse::<Format>().is_err());
    }

    #[test]
    fn parsing_rejects_unknown_formats() {
        let error = match "".parse::<Format>() {
            Ok(format) => panic!("empty string parsed as {format}"),
            Err(error) => error,
        };
        assert_eq!(error.value(), "");

        let error = match " scel".parse::<Format>() {
            Ok(format) => panic!("padded string parsed as {format}"),
            Err(error) => error,
        };
        assert_eq!(error.to_string(), "unsupported dictionary format ` scel`");
    }

    #[test]
    fn infers_format_from_path_extension() {
        assert_eq!(Format::from_path("dir.scel/词库.Qpyd"), Some(Format::Qpyd));
        assert_eq!(Format::from_path("词库.bdict"), Some(Format::Bdict));
        assert_eq!(Format::from_path("词库"), None);
        assert_eq!(Format::from_path(".scel"), None);
        assert_eq!(Format::from_path("词库.scel.txt"), None);
    }
}
