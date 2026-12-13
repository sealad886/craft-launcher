//! Catalog input checks used by both the build script and runtime.

/// The Apple Developer team that signs every official Craft App and ArtCraft Launcher (Learning
/// Machines LLC): the macOS side of the Windows publisher check.
pub const ARTCRAFT_TEAM_ID: &str = "DJ6XS33FX8";

// Keep future official apps distinct from community apps, legacy IDs and existing bundle names.
pub(crate) fn official_name_matches(id: &str, name: &str) -> bool {
    !matches!(id, "solidcraft" | "mailcraft" | "notecraft" | "solvecraft" | "printcraft")
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && name.to_ascii_lowercase().replace(' ', "-") == id
}

pub(crate) fn valid_icon_key(id: &str, digest: &str) -> bool {
    id.len() <= 80
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        // App folders live beside the shared command links in cli/bin.
        && !matches!(id, "artcraft-launcher" | "bin")
        && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && digest.len() == 64
        && digest.bytes().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_file_names_require_an_app_id_and_a_digest() {
        let digest = "ab".repeat(32);
        assert!(valid_icon_key("sample-2", &digest));
        for id in ["", "artcraft-launcher", "bin", "sample/2", "sample\\2", "sample\n2", "sample\"2"] {
            assert!(!valid_icon_key(id, &digest));
        }
        assert!(!valid_icon_key("sample-2", &format!("/{}", &digest[1..])));
    }
}
