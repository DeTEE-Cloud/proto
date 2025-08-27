// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Unlicense

pub mod types;

pub mod pb {
    pub mod app_proto {
        tonic::include_proto!("app_proto");
    }

    pub mod dtpm_proto {
        tonic::include_proto!("dtpm_proto");
    }
    use crate::common_proto;
}
