// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Unlicense

use crate::app_proto::{daemon_message_app, AppNodeResources, DaemonMessageApp};
use crate::app_proto::{AppResource, DaemonAuth, NewAppReq, NewAppRes};
use crate::common_proto::MappedPort;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Resource {
    pub memory_mib: u32,
    pub disk_size_mib: u32,
    pub vcpus: u32,
    pub port: Vec<u32>,
}

impl From<AppResource> for Resource {
    fn from(pb_val: AppResource) -> Self {
        Self {
            memory_mib: pb_val.memory_mib,
            disk_size_mib: pb_val.disk_size_mib,
            vcpus: pb_val.vcpus,
            port: pb_val.ports,
        }
    }
}
impl From<Resource> for AppResource {
    fn from(val: Resource) -> AppResource {
        AppResource {
            memory_mib: val.memory_mib,
            disk_size_mib: val.disk_size_mib,
            vcpus: val.vcpus,
            ports: val.port,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppDeployConfig {
    pub package_url: String,
    pub resource: Resource,
    #[serde(default)]
    pub app_id: String,
    #[serde(default)]
    pub admin_pubkey: String,
    pub node_pubkey: String,
    pub node_unit_price: u64,
    #[serde(default)]
    pub locked_nano: u64,
    #[serde(default)]
    pub hratls_pubkey: String,
    #[serde(default)]
    pub public_package_mr_enclave: Option<Vec<u8>>,

    pub hours: u64,
    #[serde(default)]
    pub private_package: bool,
    #[serde(default)]
    pub app_name: String,
}

impl From<NewAppReq> for AppDeployConfig {
    fn from(pb_val: NewAppReq) -> Self {
        Self {
            package_url: pb_val.package_url,
            resource: pb_val.resource.map(Resource::from).unwrap_or_default(),
            app_id: pb_val.app_id,
            admin_pubkey: pb_val.admin_pubkey,
            node_pubkey: pb_val.node_pubkey,
            node_unit_price: pb_val.price_per_unit,
            locked_nano: pb_val.locked_nano,
            hratls_pubkey: pb_val.hratls_pubkey,
            public_package_mr_enclave: pb_val.public_package_mr_enclave,
            ..Default::default()
        }
    }
}

impl From<AppDeployConfig> for NewAppReq {
    fn from(val: AppDeployConfig) -> NewAppReq {
        NewAppReq {
            package_url: val.package_url,
            resource: Some(val.resource.into()),
            app_id: val.app_id,
            admin_pubkey: val.admin_pubkey,
            node_pubkey: val.node_pubkey,
            price_per_unit: val.node_unit_price,
            locked_nano: val.locked_nano,
            hratls_pubkey: val.hratls_pubkey,
            public_package_mr_enclave: val.public_package_mr_enclave,
            app_name: val.app_name,
        }
    }
}

impl From<(u16, u16)> for MappedPort {
    fn from(val: (u16, u16)) -> Self {
        Self {
            host_port: val.0 as u32,
            guest_port: val.1 as u32,
        }
    }
}

impl From<MappedPort> for (u16, u16) {
    fn from(val: MappedPort) -> Self {
        (val.host_port as u16, val.guest_port as u16)
    }
}

impl From<DaemonAuth> for DaemonMessageApp {
    fn from(val: DaemonAuth) -> Self {
        Self {
            msg: Some(daemon_message_app::Msg::Auth(val)),
        }
    }
}

impl From<NewAppRes> for DaemonMessageApp {
    fn from(value: NewAppRes) -> Self {
        Self {
            msg: Some(daemon_message_app::Msg::NewAppRes(value)),
        }
    }
}

impl From<AppNodeResources> for DaemonMessageApp {
    fn from(value: AppNodeResources) -> Self {
        Self {
            msg: Some(daemon_message_app::Msg::AppNodeResources(value)),
        }
    }
}
