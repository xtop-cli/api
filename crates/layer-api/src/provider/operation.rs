use serde::{Deserialize, Serialize};

/// Generic provider bridge operations (xfetch-style manifest bridge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderOperation {
    Detect,
    Describe,
    Execute,
    InstallFile,
    DownloadInstall,
    InstallSource,
    NameFromPath,
    PrebuiltResolve,
    PrebuiltInstall,
}

impl ProviderOperation {
    /// Stable wire label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Detect => "detect",
            Self::Describe => "describe",
            Self::Execute => "execute",
            Self::InstallFile => "install_file",
            Self::DownloadInstall => "download_install",
            Self::InstallSource => "install_source",
            Self::NameFromPath => "name_from_path",
            Self::PrebuiltResolve => "prebuilt_resolve",
            Self::PrebuiltInstall => "prebuilt_install",
        }
    }
}
