pub mod solutions {
    automod::dir!(pub "./solutions");
}

pub mod helpers {
    pub mod computer;
}

#[cfg(feature = "animate")]
pub mod animations {
    automod::dir!(pub "./animations");
}
