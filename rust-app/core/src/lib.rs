use serde::{Deserialize, Serialize};

pub mod atlas;
pub mod chronology;
#[cfg(feature = "storage")]
pub mod git;
pub mod links;
pub mod markdown;
pub mod metadata;
mod metadata_json;
#[cfg(feature = "storage")]
mod sample;
#[cfg(feature = "storage")]
mod store;
#[cfg(feature = "storage")]
pub mod workspace;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Article {
    pub id: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub commit: String,
    pub date: String,
    pub subject: String,
    pub contains_article: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitTarget {
    pub repository: String,
    pub branch: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorkspaceInfo {
    pub generation: u32,
    pub path: String,
    pub is_default: bool,
    #[serde(default)]
    pub is_sample: bool,
    pub is_git: bool,
    pub git: Option<GitTarget>,
    pub git_note: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub message: String,
    pub index_warning: Option<String>,
}

pub fn valid_id(id: &str) -> bool {
    // Windows reserves these basenames even with an extension.
    let device = matches!(id, "con" | "prn" | "aux" | "nul")
        || (id.len() == 4
            && (id.starts_with("com") || id.starts_with("lpt"))
            && id.as_bytes()[3].is_ascii_digit());
    !device
        && !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
}
