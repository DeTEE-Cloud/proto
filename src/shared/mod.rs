// SPDX-License-Identifier: Apache-2.0

pub mod pb {
    pub mod general_proto {
        tonic::include_proto!("general_proto");
    }
    pub mod common_proto {
        tonic::include_proto!("common_proto");
    }

    // For compiling proto
    use crate::app_proto;
    use crate::vm_proto;
}
