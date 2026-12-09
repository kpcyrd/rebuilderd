use serde::Deserialize;
use std::num::ParseIntError;
use std::str::FromStr;

pub struct NamedId {
    value: i32,
}

impl NamedId {
    pub fn value(&self) -> i32 {
        self.value
    }
}

impl FromStr for NamedId {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_prefix, s) = s.rsplit_once('-').unwrap_or(("", s));
        let value = s.parse()?;
        Ok(NamedId { value })
    }
}

impl<'de> Deserialize<'de> for NamedId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse::<NamedId>().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bare_named_id() {
        let id = "42".parse::<NamedId>().unwrap();
        assert_eq!(id.value(), 42);
    }

    #[test]
    fn test_prefixed_named_id() {
        let id = "foo-42".parse::<NamedId>().unwrap();
        assert_eq!(id.value(), 42);
    }

    #[test]
    fn test_dashed_prefix_named_id() {
        let id = "foo-bar--xyz-42".parse::<NamedId>().unwrap();
        assert_eq!(id.value(), 42);
    }

    #[test]
    fn test_empty_prefixed_named_id() {
        let id = "-42".parse::<NamedId>().unwrap();
        assert_eq!(id.value(), 42);
    }
}
