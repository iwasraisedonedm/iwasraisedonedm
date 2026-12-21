use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProfileData {
    pub login: String,
    pub followers: u64,
    pub public_repos: u64,
    pub featured_repo: RepositoryData,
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
            public_repos: 1,
            featured_repo: RepositoryData {
                name: "payram".into(),
                description: Some("Pay · Transfer · Manage · Track".into()),
                stars: 0,
                language: None,
                url: "https://github.com/iwasraisedonedm/payram".into(),
                homepage: Some("https://payram-six.vercel.app".into()),
            },
            source_status: DataStatus::Unavailable,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RepositoryData {
    pub name: String,
    pub description: Option<String>,
    pub stars: u64,
    pub language: Option<String>,
    pub url: String,
    pub homepage: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_contains_only_public_profile_details() {
        let profile = ProfileData::fallback();
        assert_eq!(profile.login, "iwasraisedonedm");
        assert_eq!(profile.featured_repo.name, "payram");
        assert_eq!(
            profile.featured_repo.url,
            "https://github.com/iwasraisedonedm/payram"
        );
        assert_eq!(profile.source_status, DataStatus::Unavailable);
    }
}
