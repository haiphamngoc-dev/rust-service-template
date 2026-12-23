/// Who to greet. Valid by construction.
#[derive(Debug, PartialEq, Eq)]
pub struct Name(String);

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidName;

impl Name {
    pub const MAX_CHARS: usize = 50;

    pub fn parse(raw: &str) -> Result<Self, InvalidName> {
        let name = raw.trim();
        if name.is_empty() || name.chars().count() > Self::MAX_CHARS {
            return Err(InvalidName);
        }
        Ok(Self(name.to_owned()))
    }
}

impl Default for Name {
    fn default() -> Self {
        Self("World".to_owned())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Greeting {
    pub message: String,
}

impl Greeting {
    pub fn new(salutation: &str, name: &Name) -> Self {
        Self {
            message: format!("{salutation}, {}!", name.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_limited() {
        assert_eq!(Name::parse(" Lan "), Ok(Name("Lan".into())));
        assert_eq!(Name::parse("  "), Err(InvalidName));
        assert!(Name::parse(&"ế".repeat(50)).is_ok());
        assert!(Name::parse(&"ế".repeat(51)).is_err());
    }
}
