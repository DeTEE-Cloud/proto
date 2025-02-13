pub mod types;

pub mod pb {

    pub mod brain {
        tonic::include_proto!("brain");
    }

    pub mod dtpm {
        tonic::include_proto!("dtpm");
    }
}
