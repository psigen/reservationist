pub mod reservationist {
    pub mod v1 {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/gen/reservationist/v1/reservationist.v1.rs"
        ));
    }
}
