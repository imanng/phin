uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn phin_version() -> String {
    phin_core::version().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_the_core_version() {
        assert_eq!(phin_version(), phin_core::version());
    }
}
