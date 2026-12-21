use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProfileData {
    pub login: String,
    pub followers: u64,
    pub public_repos: u64,
    #[serde(default)]
    pub source_status: DataStatus,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DataStatus {
    Live,
    #[default]
    Snapshot,
    Unavailable,
}

impl ProfileData {
    pub fn fallback() -> Self {
        Self {
            login: "iwasraisedonedm".into(),
            followers: 1,
            public_repos: 2,
            source_status: DataStatus::Snapshot,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_contains_only_public_profile_details() {
        let profile = ProfileData::fallback();
        assert_eq!(profile.login, "iwasraisedonedm");
        assert_eq!(profile.public_repos, 2);
        assert_eq!(profile.source_status, DataStatus::Snapshot);
    }
}
