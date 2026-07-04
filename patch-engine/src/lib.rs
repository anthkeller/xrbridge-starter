use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchProfile {
    pub id: String,
    pub description: String,
    pub manifest: ManifestPatch,
    #[serde(default)]
    pub blocked_categories: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestPatch {
    #[serde(default)]
    pub uses_features: Vec<UsesFeaturePatch>,
    #[serde(default)]
    pub activity_properties: Vec<ActivityPropertyPatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsesFeaturePatch {
    pub name: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityPropertyPatch {
    pub name: String,
    pub value: String,
}

pub fn load_profile(json: &str) -> Result<PatchProfile> {
    Ok(serde_json::from_str(json)?)
}
