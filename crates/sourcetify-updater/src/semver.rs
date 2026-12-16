use std::cmp::Ordering;
use std::fmt;

use sourcetify_core::{Result, SourcetifyError};

/// Parsed Semantic Version (`major.minor.patch` with optional `-prerelease`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    /// Parses a SemVer string, optionally prefixed with `v`/`V` and optionally suffixed with `+build`.
    pub fn parse(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        let without_v = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        let without_build = without_v
            .split_once('+')
            .map_or(without_v, |(base, _)| base);

        let (core, pre) = match without_build.split_once('-') {
            Some((core, pre)) => {
                if pre.is_empty() || pre.split('.').any(str::is_empty) {
                    return Err(SourcetifyError::Config(format!(
                        "invalid SemVer prerelease in '{raw}'"
                    )));
                }
                (core, Some(pre.to_string()))
            }
            None => (without_build, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(SourcetifyError::Config(format!(
                "invalid SemVer '{raw}': expected major.minor.patch"
            )));
        }

        let parse_num = |s: &str| -> Result<u64> {
            if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err(SourcetifyError::Config(format!(
                    "invalid numeric SemVer component '{s}' in '{raw}'"
                )));
            }
            s.parse::<u64>().map_err(|err| {
                SourcetifyError::Config(format!("invalid SemVer number '{s}' in '{raw}': {err}"))
            })
        };

        Ok(Self {
            major: parse_num(parts[0])?,
            minor: parse_num(parts[1])?,
            patch: parse_num(parts[2])?,
            pre,
        })
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.pre {
            Some(pre) => write!(f, "{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| compare_prerelease(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(lhs: Option<&str>, rhs: Option<&str>) -> Ordering {
    match (lhs, rhs) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let mut a_parts = a.split('.');
            let mut b_parts = b.split('.');
            loop {
                match (a_parts.next(), b_parts.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(ai), Some(bi)) => {
                        let a_num = ai.parse::<u64>().ok();
                        let b_num = bi.parse::<u64>().ok();
                        let ord = match (a_num, b_num) {
                            (Some(an), Some(bn)) => an.cmp(&bn),
                            (Some(_), None) => Ordering::Less,
                            (None, Some(_)) => Ordering::Greater,
                            (None, None) => ai.cmp(bi),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

/// Returns `true` if `candidate` is strictly newer than `current` according to SemVer 2.0.0.
pub fn is_newer(candidate: &str, current: &str) -> Result<bool> {
    let cand = SemVer::parse(candidate)?;
    let curr = SemVer::parse(current)?;
    Ok(cand > curr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_orders_semver_versions() {
        assert!(is_newer("v0.2.0", "0.1.0").expect("valid"));
        assert!(is_newer("0.1.10", "0.1.2").expect("valid"));
        assert!(is_newer("1.0.0", "1.0.0-rc.1").expect("valid"));
        assert!(is_newer("1.0.0-alpha.10", "1.0.0-alpha.2").expect("valid"));
        assert!(is_newer("1.0.0-alpha", "1.0.0-1").expect("valid"));

        assert!(!is_newer("v0.1.0", "0.1.0").expect("equal"));
        assert!(!is_newer("0.1.0", "0.2.0").expect("older"));
        assert!(!is_newer("0.2.0+build.99", "0.2.0").expect("build metadata ignored"));
        assert!(!is_newer("1.0.0-beta", "1.0.0").expect("prerelease < release"));
    }

    #[test]
    fn rejects_malformed_semver_strings() {
        for bad in ["", "latest", "1.2", "1.2.3.4", "1.2.3-", "1.-2.3"] {
            assert!(
                SemVer::parse(bad).is_err(),
                "expected error for malformed semver {bad:?}"
            );
        }
    }
}
