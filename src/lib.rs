pub mod pb {

    pub mod brain {
        tonic::include_proto!("brain");
    }

    pub mod dtpm {
        tonic::include_proto!("dtpm");
    }
}

pub mod types;
