use anyhow::{bail, Context, Result};
use regex::Regex;
use std::{fs, path::Path};
use url::Url;

struct Rule {
    pattern: Regex,
    destination: String,
}

pub struct Redirects(Vec<Rule>);

impl Redirects {
    pub fn read(root: &Path) -> Result<Self> {
        let path = root.join("_redirects");
        let input = match fs::read_to_string(&path) {
            Ok(input) => input,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Self(vec![])),
            Err(error) => return Err(error).context("cannot read _redirects"),
        };
        let mut rules = Vec::new();
        for (index, line) in input.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<_> = line.split_whitespace().collect();
            if !(2..=3).contains(&fields.len())
                || !fields[0].starts_with('/')
                || fields[0].matches('*').count() > 1
                || fields.get(2).is_some_and(|status| {
                    !status
                        .parse::<u16>()
                        .is_ok_and(|code| (300..400).contains(&code))
                })
            {
                bail!(
                    "invalid or unsupported _redirects rule on line {}",
                    index + 1
                );
            }
            let pattern = fields[0]
                .split('*')
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join("(.*)");
            rules.push(Rule {
                pattern: Regex::new(&format!("^{pattern}$"))?,
                destination: fields[1].to_owned(),
            });
        }
        Ok(Self(rules))
    }

    pub fn resolve(&self, url: &Url) -> Result<(Url, bool)> {
        let mut current = url.clone();
        let mut seen = std::collections::BTreeSet::new();
        let mut redirected = false;
        while seen.len() < 100 && seen.insert(current.to_string()) {
            let Some((rule, captures)) = self.0.iter().find_map(|rule| {
                rule.pattern
                    .captures(current.path())
                    .map(|captures| (rule, captures))
            }) else {
                return Ok((current, redirected));
            };
            let splat = captures.get(1).map_or("", |value| value.as_str());
            let destination = rule.destination.replace(":splat", splat);
            current = current
                .join(&destination)
                .context("invalid redirect destination")?;
            redirected = true;
            if current.origin() != url.origin() {
                return Ok((current, true));
            }
        }
        bail!(
            "redirect loop or chain exceeds 100 steps involving {}",
            current.path()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_match_splat_and_chain() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("_redirects"),
            "/old/* /middle/:splat 301\n/old/* /wrong/:splat 302\n/middle/* /new/:splat\n",
        )
        .unwrap();
        let redirects = Redirects::read(root.path()).unwrap();
        let (target, applied) = redirects
            .resolve(&Url::parse("https://example.com/old/a").unwrap())
            .unwrap();
        assert!(applied);
        assert_eq!(target.path(), "/new/a");
    }
}
