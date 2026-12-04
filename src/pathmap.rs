use std::collections::HashMap;

/// Translate a stored Windows path when an explicit container mapping matches.
/// Without a matching mapping, preserve the original path for native aria2.
pub fn translate_download_path(raw: &str, path_mapping: &HashMap<String, String>) -> String {
    let normalized = raw.replace('\\', "/");

    // Longest-prefix match first so more specific mappings win.
    let mut candidates: Vec<(&String, &String)> = path_mapping.iter().collect();
    candidates.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));

    for (win, container) in candidates {
        let win_norm = win.replace('\\', "/");
        if matches_prefix(&normalized, &win_norm) {
            let rest = &normalized[win_norm.len()..];
            let rest = rest.trim_start_matches('/');
            let joined = format!("{}/{}", container.trim_end_matches('/'), rest);
            let joined = joined.trim_end_matches('/').to_string();
            return if joined.is_empty() {
                container.trim_end_matches('/').to_string()
            } else {
                joined
            };
        }
    }

    // Without an explicit mapping, aria2 is expected to understand the stored
    // path directly (for example, Windows-native aria2 receiving D:\Downloads).
    raw.to_string()
}

/// Case-insensitive check that path starts with prefix at a component boundary.
fn matches_prefix(path: &str, prefix: &str) -> bool {
    if prefix.is_empty() {
        return true;
    }
    if path.len() < prefix.len() {
        return false;
    }
    let path_upper = path.to_uppercase();
    let prefix_upper = prefix.to_uppercase();
    if !path_upper.starts_with(&prefix_upper) {
        return false;
    }
    if path.len() == prefix.len() {
        return true;
    }
    // The character after the prefix must be a path separator.
    matches!(path.as_bytes().get(prefix.len()), Some(b'/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn mapping() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("D:\\[HttpSharing]".to_string(), "/data/downloads".to_string());
        m
    }

    #[test]
    fn translates_prefixed_path() {
        let out = translate_download_path(
            "D:\\[HttpSharing]\\Anime\\Foo",
            &mapping(),
        );
        assert_eq!(out, "/data/downloads/Anime/Foo");
    }

    #[test]
    fn default_root_maps_to_dir() {
        let out = translate_download_path(
            "D:\\[HttpSharing]\\AnimeDL",
            &mapping(),
        );
        assert_eq!(out, "/data/downloads/AnimeDL");
    }

    #[test]
    fn empty_prefix_default() {
        let out = translate_download_path(
            "D:\\[HttpSharing]\\AnimeDL",
            &mapping(),
        );
        assert_eq!(out, "/data/downloads/AnimeDL");
    }

    #[test]
    fn no_mapping_passthrough() {
        let empty = HashMap::new();
        let raw = r"D:\[HttpSharing]\Anime";
        let out = translate_download_path(raw, &empty);
        assert_eq!(out, raw);
    }
}
