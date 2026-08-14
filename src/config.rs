
use std::fmt::{Debug, Display, Formatter};
use std::str::FromStr;
use std::time::Duration;

use http::header::HeaderValue;
use humantime::{format_duration, parse_duration};

use crate::{Error, Result};

#[derive(Debug, Clone)]
pub(crate) enum ConfigValue<T> {
    Parsed(T),
    Deferred(String),
}

impl<T: Display> Display for ConfigValue<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl<T> From<T> for ConfigValue<T> {
    fn from(value: T) -> Self { panic!("STUB: not implemented") }
}

impl<T: Parse + Clone> ConfigValue<T> {
    pub(crate) fn parse(&mut self, v: impl Into<String>) { panic!("STUB: not implemented") }

    pub(crate) fn get(&self) -> Result<T> { panic!("STUB: not implemented") }
}

impl<T: Default> Default for ConfigValue<T> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub(crate) trait Parse: Sized {
    fn parse(v: &str) -> Result<Self>;
}

impl Parse for bool {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl Parse for Duration {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl Parse for usize {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl Parse for u32 {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

impl Parse for HeaderValue {
    fn parse(v: &str) -> Result<Self> { panic!("STUB: not implemented") }
}

pub(crate) fn fmt_duration(duration: &ConfigValue<Duration>) -> String { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_parse_duration() {
        let duration = Duration::from_secs(60);
        assert_eq!(Duration::parse("60 seconds").unwrap(), duration);
        assert_eq!(Duration::parse("60 s").unwrap(), duration);
        assert_eq!(Duration::parse("60s").unwrap(), duration)
    }
}
