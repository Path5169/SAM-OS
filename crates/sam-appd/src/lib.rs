use sam_ipc::{RiskTier, SamError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppCapability {
    pub name: String,
    pub description: String,
    pub risk_tier: RiskTier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: String,
    pub dbus_service: String,
    pub capabilities: Vec<AppCapability>,
}

#[derive(Debug, Default)]
pub struct AppRegistry {
    apps: HashMap<String, AppManifest>,
}

impl AppRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_manifest(&mut self, manifest: AppManifest) -> Result<(), SamError> {
        if manifest.api_version != "sam.app/v1" {
            return Err(SamError::ValidationFailed(format!(
                "Unsupported manifest api_version: {}",
                manifest.api_version
            )));
        }
        self.apps.insert(manifest.id.clone(), manifest);
        Ok(())
    }

    pub fn discover(&self, capability_name: &str) -> Vec<(&AppManifest, &AppCapability)> {
        let mut matches = Vec::new();
        for app in self.apps.values() {
            for cap in &app.capabilities {
                if cap.name == capability_name {
                    matches.push((app, cap));
                }
            }
        }
        matches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_discovers_capabilities() {
        let mut reg = AppRegistry::new();
        let manifest = AppManifest {
            id: "org.samos.notes".into(),
            name: "SAM Notes".into(),
            version: "1.0.0".into(),
            api_version: "sam.app/v1".into(),
            dbus_service: "org.samos.notes".into(),
            capabilities: vec![AppCapability {
                name: "document.save".into(),
                description: "Save active note".into(),
                risk_tier: RiskTier::Tier2StateChange,
            }],
        };
        reg.register_manifest(manifest).unwrap();
        let found = reg.discover("document.save");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0.id, "org.samos.notes");
    }
}
