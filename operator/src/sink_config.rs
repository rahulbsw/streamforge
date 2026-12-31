use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Debug, Clone, JsonSchema)]
#[serde(default)]
pub struct DestinationSinkConfig {
    #[serde(rename = "type")]
    pub sink_type: String,
    #[serde(flatten)]
    pub properties: BTreeMap<String, serde_json::Value>,
}

impl Default for DestinationSinkConfig {
    fn default() -> Self {
        Self {
            sink_type: "kafka".into(),
            properties: BTreeMap::default(),
        }
    }
}
