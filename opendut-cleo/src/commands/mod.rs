pub mod apply;
pub mod cluster_deployment;
pub mod cluster_descriptor;
pub mod device;
pub mod peer;
pub mod network_interface;
pub mod decode_setup_string;
pub mod generate_setup_string;
pub mod completions;
pub mod setup;
pub mod wait;
#[cfg(feature = "viper")]
pub mod viper_source;
#[cfg(feature = "viper")]
pub mod viper_test_run;
#[cfg(feature = "viper")]
pub mod viper_run_deployment;

#[cfg(feature = "viper")]
pub fn warn_viper_is_experimental() {
    eprintln!("VIPER functions are experimental and still under development. Features may change in future releases.");
}
