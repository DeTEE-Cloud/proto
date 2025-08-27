// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Unlicense

use crate::sgx::pb::dtpm_proto;
use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tar::{Archive, Builder};
use zstd::{Decoder, Encoder};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DtpmConfig {
    pub filesystems: Vec<FileEntry>,
    pub environments: Vec<EnvironmentEntry>,
    pub child_processes: Vec<ChildProcess>,
}

impl From<dtpm_proto::DtpmConfigData> for DtpmConfig {
    fn from(pb_val: dtpm_proto::DtpmConfigData) -> Self {
        DtpmConfig {
            filesystems: vec![],
            environments: pb_val
                .environments
                .into_iter()
                .map(EnvironmentEntry::from)
                .collect(),
            child_processes: pb_val
                .child_processes
                .into_iter()
                .map(ChildProcess::from)
                .collect(),
        }
    }
}

impl From<DtpmConfig> for dtpm_proto::DtpmConfigData {
    fn from(val: DtpmConfig) -> dtpm_proto::DtpmConfigData {
        dtpm_proto::DtpmConfigData {
            environments: val.environments.into_iter().map(Into::into).collect(),
            child_processes: val.child_processes.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Encode, Decode)]
pub struct FileEntry {
    pub path: String,
    pub content: FileContent,
}

impl From<dtpm_proto::FileEntry> for FileEntry {
    fn from(pb_val: dtpm_proto::FileEntry) -> Self {
        FileEntry {
            path: pb_val.path,
            content: match pb_val.content {
                Some(dtpm_proto::file_entry::Content::Data(data)) => FileContent::Data(data),
                Some(dtpm_proto::file_entry::Content::Archive(archive_data)) => {
                    FileContent::Archive(archive_data)
                }
                _ => FileContent::Data(vec![]),
            },
        }
    }
}
impl From<FileEntry> for dtpm_proto::FileEntry {
    fn from(val: FileEntry) -> dtpm_proto::FileEntry {
        dtpm_proto::FileEntry {
            path: val.path,
            content: match val.content {
                FileContent::Path(_) => unimplemented!(),
                FileContent::Data(data) => Some(dtpm_proto::file_entry::Content::Data(data)),
                FileContent::Archive(file_entry) => {
                    Some(dtpm_proto::file_entry::Content::Archive(file_entry))
                }
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Encode, Decode)]
pub enum FileContent {
    #[serde(rename = "path")]
    Path(String),
    #[serde(rename = "data")]
    Data(Vec<u8>),
    #[serde(rename = "directory")]
    Archive(Vec<u8>),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnvironmentEntry {
    pub name: String,
    pub value: String,
}

impl From<dtpm_proto::EnvironmentEntry> for EnvironmentEntry {
    fn from(pb_val: dtpm_proto::EnvironmentEntry) -> Self {
        EnvironmentEntry {
            name: pb_val.name,
            value: pb_val.value,
        }
    }
}

impl From<EnvironmentEntry> for dtpm_proto::EnvironmentEntry {
    fn from(val: EnvironmentEntry) -> dtpm_proto::EnvironmentEntry {
        dtpm_proto::EnvironmentEntry {
            name: val.name,
            value: val.value,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChildProcess {
    pub path: String,
    pub arguments: Vec<String>,
    pub restart: Option<RestartPolicy>,
}

impl From<dtpm_proto::ChildProcess> for ChildProcess {
    fn from(pb_val: dtpm_proto::ChildProcess) -> Self {
        ChildProcess {
            path: pb_val.path,
            arguments: pb_val.arguments,
            restart: pb_val.restart.map(RestartPolicy::from),
        }
    }
}

impl From<ChildProcess> for dtpm_proto::ChildProcess {
    fn from(val: ChildProcess) -> dtpm_proto::ChildProcess {
        dtpm_proto::ChildProcess {
            path: val.path,
            arguments: val.arguments,
            restart: val.restart.map(Into::into),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct RestartPolicy {
    pub max_retries: u32,
    pub delay_seconds: u32,
    pub policy: Option<RestartPolicyType>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum RestartPolicyType {
    Always(bool),
    OnNonZeroExit(bool),
}

impl Default for RestartPolicyType {
    fn default() -> Self {
        RestartPolicyType::Always(true)
    }
}
impl From<dtpm_proto::RestartPolicy> for RestartPolicy {
    fn from(pb_val: dtpm_proto::RestartPolicy) -> Self {
        RestartPolicy {
            max_retries: pb_val.max_retries,
            delay_seconds: pb_val.delay_seconds,
            policy: match pb_val.policy_type {
                Some(dtpm_proto::restart_policy::PolicyType::Always(_)) => {
                    Some(RestartPolicyType::Always(true))
                }
                Some(dtpm_proto::restart_policy::PolicyType::OnNonZeroExit(_)) => {
                    Some(RestartPolicyType::OnNonZeroExit(true))
                }
                None => None,
            },
        }
    }
}

impl From<RestartPolicy> for dtpm_proto::RestartPolicy {
    fn from(val: RestartPolicy) -> dtpm_proto::RestartPolicy {
        dtpm_proto::RestartPolicy {
            max_retries: val.max_retries,
            delay_seconds: val.delay_seconds,
            policy_type: match val.policy {
                Some(RestartPolicyType::Always(_)) => {
                    Some(dtpm_proto::restart_policy::PolicyType::Always(true))
                }
                Some(RestartPolicyType::OnNonZeroExit(_)) => {
                    Some(dtpm_proto::restart_policy::PolicyType::OnNonZeroExit(true))
                }
                None => None,
            },
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Disk Access Error: {0}")]
    DiskAccess(#[from] std::io::Error),
    #[error("Yaml Error: {0}")]
    SerdeYaml(#[from] serde_yaml::Error),
}

type Result<T> = std::result::Result<T, Error>;

impl DtpmConfig {
    pub fn from_path(path: &str) -> Result<Self> {
        let config_str = std::fs::read_to_string(path)?;
        Ok(serde_yaml::from_str(&config_str)?)
    }

    pub fn load_data(mut self) -> Result<Self> {
        for file_entry in self.filesystems.iter_mut() {
            if let FileContent::Path(content_path) = &file_entry.content {
                if Path::new(content_path).is_dir() {
                    let compressed_data = compress_directory(content_path)?;
                    file_entry.content = FileContent::Archive(compressed_data);
                } else {
                    let content = std::fs::read(content_path)
                        .unwrap_or_else(|_| panic!("Unable to read file {content_path}"));
                    file_entry.content = FileContent::Data(content);
                }
            }
        }

        Ok(self)
    }
}

pub fn compress_directory(input_dir: &str) -> Result<Vec<u8>> {
    let path = format!("{}/", input_dir.split('/').next_back().unwrap_or("files"));
    let mut tar_builder = Builder::new(Encoder::new(Vec::new(), 3)?);

    tar_builder.append_dir_all(path, input_dir)?;

    tar_builder.finish()?;

    let zstd_encoder = tar_builder.into_inner()?;
    let compressed_data = zstd_encoder.finish()?;

    Ok(compressed_data)
}

pub fn decompress_directory(dst: &str, archive_buff: Vec<u8>) -> Result<()> {
    /*
    for entry in Archive::new(Decoder::new(archive_buff.as_slice())?).entries()? {
        let entry = entry?;
        let path = entry.path();
        println!(
            "Entry: {:?}; type {:?}; size: {}",
            path?,
            entry.header().entry_type(),
            entry.size()
        );
    }
    */
    let mut archive = Archive::new(Decoder::new(archive_buff.as_slice())?);

    for entry in archive.entries()? {
        let mut file = entry?;
        let file_path = format!("{dst}/{}", &file.path()?.to_string_lossy());
        if file.header().entry_type() == tar::EntryType::Directory {
            std::fs::create_dir_all(file_path)?;
        } else {
            file.unpack(file_path)?;
        }
    }

    Ok(())
}
