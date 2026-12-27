//! HoriCrack's launcher updates come from its own GitHub releases: the newest release with an
//! archive for this platform, pinned by the `SHA256SUMS` published in that same release.
//! No upstream signing keys are involved.
use crate::backend::{self, Pinned, Release};
use std::io::Read;

/// The download base for assets of a release tag on this fork's GitHub repo.
pub fn bases() -> Vec<String> {
    vec![format!(
        "https://github.com/{}/releases/download/{{tag}}/{{file}}",
        backend::REPO
    )]
}

/// Whether `tag` names a launcher release of this fork (`launcher@1.0.1` or the first `v1.0.x` line).
pub fn is_launcher_tag(tag: &str) -> bool {
    backend::is_launcher_tag(tag)
        || (tag.starts_with("v1.0.") && tag[5..].chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// The `SHA256SUMS` of `tag`, checked for the expected shape, and the SHA-256 it names for `asset`.
pub fn pinned_asset(tag: &str, asset: &str) -> Result<(Pinned, Vec<u8>), String> {
    let sums = crate::dist::small_from(
        &bases(),
        tag,
        horizon_release_sign::SUMS,
        crate::dist::MAX_SUMS,
        |_| Ok(()),
    )?
    .ok_or_else(|| format!("{tag} has no {} on GitHub.", horizon_release_sign::SUMS))?;
    let sha256 = sha256_in(&sums, asset).ok_or_else(|| {
        format!(
            "{} of {tag} has no SHA-256 in {}.",
            asset,
            horizon_release_sign::SUMS
        )
    })?;
    let pinned = Pinned {
        bases: bases(),
        tag: tag.to_owned(),
        name: asset.to_owned(),
        sha256,
        size: None,
    };
    Ok((pinned, sums))
}

/// The SHA-256 for `name` in a `SHA256SUMS` file (`<hex>  <name>`), case-insensitive on hex.
pub fn sha256_in(sums: &[u8], name: &str) -> Option<String> {
    let text = std::str::from_utf8(sums).ok()?;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?;
        if hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && file.eq_ignore_ascii_case(name)
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// The launcher releases GitHub offers for this platform, excluding drafts and pre-releases.
pub fn available_releases() -> Vec<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/releases?per_page=30",
        backend::REPO
    );
    let Ok(Some(response)) = crate::dist::open(&url) else {
        return Vec::new();
    };
    let mut body = Vec::new();
    if crate::dist::AtMost::new(response.into_reader(), 4 << 20, &url)
        .read_to_end(&mut body)
        .is_err()
    {
        return Vec::new();
    }
    parse_releases(&body, backend::launcher_asset().unwrap_or_default())
}

/// Parses GitHub's `/releases` JSON into launcher updates with this platform's archive.
pub fn parse_releases(body: &[u8], asset: &str) -> Vec<Release> {
    let Ok(list) = serde_json::from_slice::<Vec<serde_json::Value>>(body) else {
        return Vec::new();
    };
    list.into_iter()
        .filter(|r| {
            !r.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
                && !r
                    .get("prerelease")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
        })
        .filter_map(|r| {
            let tag = r.get("tag_name")?.as_str()?;
            if !is_launcher_tag(tag) {
                return None;
            }
            let found = r
                .get("assets")?
                .as_array()?
                .iter()
                .find(|a| a.get("name").and_then(|v| v.as_str()) == Some(asset))?;
            let name = found.get("name")?.as_str()?.to_owned();
            let size = found.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            Some(Release {
                tag: tag.to_owned(),
                name: r
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(tag)
                    .to_owned(),
                body: r
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned(),
                date: r
                    .get("published_at")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned(),
                time: String::new(),
                asset: Some((name, size)),
                prerelease: false,
                nightly: None,
                minecraft: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_launcher_tags_are_recognised() {
        assert!(is_launcher_tag("launcher@1.0.1"));
        assert!(is_launcher_tag("v1.0.1"));
        assert!(!is_launcher_tag("v2026.12.25"));
        assert!(!is_launcher_tag("nightly-2026-12-25-abc"));
    }

    #[test]
    fn sums_pick_the_named_archive_and_ignore_other_lines() {
        let sums = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  other.zip\n\
                     BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB  horizon-launcher-windows-x64.zip\n";
        assert_eq!(
            sha256_in(sums, "horizon-launcher-windows-x64.zip"),
            Some("b".repeat(64))
        );
        assert_eq!(sha256_in(sums, "missing.zip"), None);
        assert_eq!(sha256_in(b"short  x.zip", "x.zip"), None);
    }

    #[test]
    fn github_releases_only_offer_our_platform_archive() {
        let json = serde_json::json!([
            {
                "tag_name": "launcher@1.0.1",
                "name": "HoriCrack 1.0.1",
                "draft": false,
                "prerelease": false,
                "assets": [{"name": "horizon-launcher-windows-x64.zip", "size": 12}]
            },
            {
                "tag_name": "v2026.12.25",
                "draft": false,
                "prerelease": false,
                "assets": [{"name": "horizon-launcher-windows-x64.zip", "size": 12}]
            },
            {
                "tag_name": "launcher@1.0.2",
                "draft": true,
                "prerelease": false,
                "assets": [{"name": "horizon-launcher-windows-x64.zip", "size": 12}]
            }
        ]);
        let list = parse_releases(
            &serde_json::to_vec(&json).unwrap(),
            "horizon-launcher-windows-x64.zip",
        );
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].tag, "launcher@1.0.1");
        assert_eq!(
            list[0].asset,
            Some(("horizon-launcher-windows-x64.zip".into(), 12))
        );
        assert!(parse_releases(
            &serde_json::to_vec(&json).unwrap(),
            "horizon-launcher-linux-x86_64.tar.gz"
        )
        .is_empty());
    }
}
