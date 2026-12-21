use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum PreferenceValue {
    Bool(bool),
    Integer(i64),
    Number(f64),
    Text(String),
}
