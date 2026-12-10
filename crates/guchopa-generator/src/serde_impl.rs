//! `Serialize` and `Deserialize` for [`Style`].
//!
//! A style is written as its name: `"mixed"`, `"sign-heavy"` or
//! `"classic"`. Reading is strict, like the reading of `guchopa-core`: a
//! style is read from its name and from nothing else. The derived code for
//! an enum without fields would also read a map with the name as its only
//! key.
//!
//! [`Stats`](crate::Stats) derives `Serialize` next to its definition.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Serialize, Serializer};

use crate::Style;

/// The names of the styles, for the message about an unknown name.
const NAMES: [&str; 3] = [
    Style::Mixed.name(),
    Style::SignHeavy.name(),
    Style::Classic.name(),
];

impl Serialize for Style {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Style {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Style, D::Error> {
        struct StyleName;

        impl Visitor<'_> for StyleName {
            type Value = Style;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("the name of a style")
            }

            fn visit_str<E: de::Error>(self, name: &str) -> Result<Style, E> {
                Style::from_name(name).ok_or_else(|| E::unknown_variant(name, &NAMES))
            }
        }

        deserializer.deserialize_str(StyleName)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{Stats, Style};

    #[test]
    fn a_style_is_written_as_its_name() {
        for style in Style::ALL {
            let value = serde_json::to_value(style).unwrap();
            assert_eq!(value, json!(style.name()));
            assert_eq!(serde_json::from_value::<Style>(value).unwrap(), style);
        }
        assert_eq!(
            serde_json::to_string(&Style::SignHeavy).unwrap(),
            "\"sign-heavy\""
        );
    }

    #[test]
    fn a_style_is_read_from_its_name_only() {
        let error = serde_json::from_str::<Style>("\"easy\"").unwrap_err();
        assert_eq!(
            error.to_string(),
            "unknown variant `easy`, expected one of `mixed`, `sign-heavy`, `classic` \
             at line 1 column 6"
        );
        for other in [
            json!("Mixed"),
            json!("SignHeavy"),
            json!("sign_heavy"),
            json!(0),
            json!(null),
            json!(["mixed"]),
            json!({ "mixed": null }),
        ] {
            let error = serde_json::from_value::<Style>(other.clone()).unwrap_err();
            let message = error.to_string();
            assert!(
                message.contains("unknown variant") || message.contains("the name of a style"),
                "{other}: {message}"
            );
        }
    }

    #[test]
    fn stats_are_written_with_their_field_names() {
        let stats = Stats {
            givens: 4,
            signs: 6,
            attempts: 1,
        };
        assert_eq!(
            serde_json::to_string(&stats).unwrap(),
            r#"{"givens":4,"signs":6,"attempts":1}"#
        );
    }
}
