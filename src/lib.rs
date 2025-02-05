pub mod pb {
    pub mod shared {
        tonic::include_proto!("shared");
    }
    pub mod daemon {
        tonic::include_proto!("deamon");
    }

    pub mod brain {
        tonic::include_proto!("brain");
    }

    pub mod dtpm {
        tonic::include_proto!("dtpm");
    }
}

pub mod types;
