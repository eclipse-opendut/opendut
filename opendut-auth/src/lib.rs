pub mod types;

use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(feature = "public_client")] {
        pub mod public;
    }
}

cfg_if! {
    if #[cfg(any(feature = "confidential_client", feature = "registration_client"))] {
        use jiff::SignedDuration;
        const TOKEN_GRACE_PERIOD: SignedDuration = SignedDuration::from_secs(10);

        pub mod confidential;
    }
}
cfg_if! {
    if #[cfg(feature = "registration_client")] {
        pub mod registration;
    }
}
