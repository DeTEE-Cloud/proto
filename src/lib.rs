// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Unlicense

pub mod sgx;
pub mod shared;
pub mod snp;

pub use sgx::pb::app_proto;
pub use shared::pb::{common_proto, general_proto};
pub use snp::pb::vm_proto;
