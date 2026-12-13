//! Catalog fields used as file names by both the build script and runtime.

pub(crate) fn valid_icon_key(id: &str, digest: &str) -> bool {
    id.len() <= 80
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id != "artcraft-launcher"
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
        for id in ["", "artcraft-launcher", "sample/2", "sample\\2", "sample\n2", "sample\"2"] {
            assert!(!valid_icon_key(id, &digest));
        }
        assert!(!valid_icon_key("sample-2", &format!("/{}", &digest[1..])));
    }
}
