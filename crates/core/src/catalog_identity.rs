//! Build-time install policy, reviewed separately from the signed website catalog.

use crate::catalog_inputs::{ARTCRAFT_TEAM_ID, official_name_matches};

#[derive(serde::Deserialize)]
pub struct Identity {
    pub id: String,
    pub name: String,
    pub repo: String,
    pub former_repo: Option<String>,
    #[serde(default)]
    pub former_ids: Vec<String>,
    #[serde(default)]
    pub former_names: Vec<String>,
    pub kind: String,
    pub publisher: String,
    pub msi_publisher: Option<String>,
    pub bundle: Option<String>,
    #[serde(default)]
    pub former_bundles: Vec<String>,
    pub mac_team: Option<String>,
    pub mac_bundle_name: Option<String>,
}

impl Identity {
    pub fn approved(&self) -> bool {
        if self.mac_bundle_name.as_ref().is_some_and(|name| name != &self.name) {
            return false;
        }
        if self.kind == "official" {
            let aliases = if self.id == "pdfcraft" {
                self.former_ids == ["printcraft"] && self.former_names == ["PrintCraft"]
            } else {
                self.former_ids.is_empty() && self.former_names.is_empty()
            };
            return official_name_matches(&self.id, &self.name)
                && self.repo == format!("storytold/{}", self.id)
                && self.former_repo.is_none()
                && self.publisher == "ArtCraft"
                && self.msi_publisher.is_none()
                && self.bundle.is_none()
                && self.mac_team.as_deref() == Some(ARTCRAFT_TEAM_ID)
                && self.former_bundles.is_empty()
                && aliases;
        }
        if self.kind != "community" || !self.former_ids.is_empty() || !self.former_names.is_empty() {
            return false;
        }
        match self.id.as_str() {
            "solidcraft" => {
                self.name == "SolidCraft"
                    && self.repo == "tangency-labs/solidcraft"
                    && self.former_repo.is_none()
                    && self.publisher == "Tangency Labs"
                    && self.msi_publisher.as_deref() == Some("SolidCraft contributors")
                    && self.bundle.as_deref() == Some("io.tangencylabs.solidcraft")
                    && self.former_bundles == ["ai.storyteller.solidcraft", "ai.storyteller.solvecraft"]
                    && self.mac_team.as_deref() == Some("G5QA5U5X2S")
            }
            "mailcraft" => {
                self.name == "MailCraft"
                    && matches!(
                        (self.repo.as_str(), self.former_repo.as_deref()),
                        ("UCSLabs/mailcraft", Some("UCS-Care-Group/mailcraft")) | ("UCS-Care-Group/mailcraft", None)
                    )
                    && self.publisher == "UCS Labs"
                    && self.msi_publisher.as_deref() == Some("MailCraft contributors")
                    && self.bundle.as_deref() == Some("io.github.billsecond.mailcraft")
                    && self.former_bundles.is_empty()
                    && self.mac_team.is_none()
            }
            "notecraft" => {
                self.name == "NoteCraft"
                    && self.repo == "AlienTechSoftware/notecraft"
                    && self.former_repo.is_none()
                    && self.publisher == "AlienTech"
                    && self.msi_publisher.as_deref() == Some("AlienTech Software")
                    && self.bundle.as_deref() == Some("com.alientechsoftware.notecraft")
                    && self.former_bundles.is_empty()
                    && self.mac_team.is_none()
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_rows_cannot_reassign_install_identities() {
        #[derive(serde::Deserialize)]
        struct Catalog {
            apps: Vec<Identity>,
        }
        let mut catalog: Catalog = toml::from_str(std::str::from_utf8(crate::hosted_catalog::BUILD_CATALOG_TOML).unwrap()).unwrap();
        let mut apps = catalog.apps.iter_mut();
        let official = apps.find(|app| app.id == "photocraft").unwrap();
        assert!(official.approved());
        official.former_repo = Some("other/photocraft".into());
        assert!(!official.approved());
        official.former_repo = None;
        official.mac_team = None;
        assert!(!official.approved());
        let official_name = official.name.clone();
        let community = catalog.apps.iter_mut().find(|app| app.id == "solidcraft").unwrap();
        assert!(community.approved());
        community.mac_bundle_name = Some(official_name);
        assert!(!community.approved());
        community.mac_bundle_name = None;
        community.former_bundles.push("ai.storyteller.photocraft".into());
        assert!(!community.approved());
        community.former_bundles.pop();
        community.repo = "other/solidcraft".into();
        assert!(!community.approved());
    }
}
