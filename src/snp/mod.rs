// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Unlicense

pub mod pb {
    pub mod vm_proto {
        tonic::include_proto!("vm_proto");
    }

    use crate::common_proto;
}

use pb::vm_proto as snp_proto;

impl From<snp_proto::NewVmResp> for snp_proto::VmDaemonMessage {
    fn from(value: snp_proto::NewVmResp) -> Self {
        snp_proto::VmDaemonMessage {
            msg: Some(snp_proto::vm_daemon_message::Msg::NewVmResp(value)),
        }
    }
}

impl From<snp_proto::UpdateVmResp> for snp_proto::VmDaemonMessage {
    fn from(value: snp_proto::UpdateVmResp) -> Self {
        snp_proto::VmDaemonMessage {
            msg: Some(snp_proto::vm_daemon_message::Msg::UpdateVmResp(value)),
        }
    }
}

impl From<snp_proto::VmNodeResources> for snp_proto::VmDaemonMessage {
    fn from(value: snp_proto::VmNodeResources) -> Self {
        snp_proto::VmDaemonMessage {
            msg: Some(snp_proto::vm_daemon_message::Msg::VmNodeResources(value)),
        }
    }
}
