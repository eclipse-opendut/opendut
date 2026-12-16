use std::ops::Not;
use std::process::ExitCode;
use std::time::Duration;
use backon::{ConstantBuilder, Retryable};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use console::Style;
use indoc::formatdoc;
use tracing::metadata::LevelFilter;
use uuid::Uuid;
use opendut_carl_api::carl::CarlClient;
use opendut_carl_api::carl::metadata::version_compatibility::VersionCompatibilityInfo;
use opendut_model::proto::util::VersionInfo;
use opendut_model::topology::{DeviceId, DeviceName};
use opendut_util::pem::{self, ClientAuth, Pem, PemFromConfig};
use opendut_util::settings::{load_config, FileFormat, LoadedConfig};

mod commands;
mod output;
pub mod parse;

use output::OutputFormat;

type Error = String;
type Result<T> = std::result::Result<T, Error>;

shadow_rs::shadow!(app_info);
shadow_formatted_version::from_shadow!(app_info);

/// CLEO is a command line tool to manage openDuT resources.
#[derive(Parser)]
#[command(author, about, long_about = None)]
#[command(long_version = crate::FORMATTED_VERSION)]
struct Args {
    #[command(subcommand)]
    command: Commands,
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
}

#[derive(Subcommand)]
enum Commands {
    ///Authenticate CLEO with setup string
    Setup(commands::setup::SetupCli),
    ///Display openDuT resources
    List {
        #[command(subcommand)]
        resource: ListResource,
        ///JSON, prettified JSON or table as output format
        #[arg(global = true, value_enum, short, long, default_value_t=OutputFormat::Table)]
        output: OutputFormat,
    },
    /// Create openDuT resources from specifications files
    Apply(commands::apply::ApplyCli),
    ///Create openDuT resource
    Create {
        #[command(subcommand)]
        resource: Box<CreateResource>,
        ///Table, JSON or prettified JSON as output format
        #[arg(global = true, value_enum, short, long, default_value_t=OutputFormat::Table)]
        output: OutputFormat,
    },
    GenerateSetupString(commands::generate_setup_string::GenerateSetupStringCli),
    DecodeSetupString(commands::decode_setup_string::DecodeSetupStringCli),
    ///Describe openDuT resource
    Describe {
        ///Name of openDuT resource
        #[command(subcommand)]
        resource: DescribeResource,
        ///JSON, prettified JSON or table as output format
        #[arg(global = true, value_enum, short, long, default_value_t=OutputFormat::Table)]
        output: OutputFormat,
    },
    ///Find openDuT resource
    Find {
        ///Name of openDuT resource
        #[command(subcommand)]
        resource: FindResource,
        ///JSON, prettified JSON or table as output format
        #[arg(global = true, value_enum, short, long, default_value_t=OutputFormat::Table)]
        output: OutputFormat,
    },
    ///Delete openDuT resource
    Delete {
        ///Name of openDuT resource
        #[command(subcommand)]
        resource: DeleteResource,
    },
    /// Wait for a resource
    Await {
        #[command(subcommand)]
        resource: AwaitResource,
    },
    ///Show the configuration that CLEO currently uses
    Config,
    /// Generates shell completion
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell
    },
}

#[derive(Subcommand)]
enum ListResource {
    #[command(alias="cluster-descriptor", alias="cluster-configurations")]
    ClusterDescriptors(commands::cluster_descriptor::list::ListClusterDescriptorsCli),
    #[command(alias="cluster-deployment")]
    ClusterDeployments(commands::cluster_deployment::list::ListClusterDeploymentsCli),
    #[command(alias="peer")]
    Peers(commands::peer::list::ListPeersCli),
    #[command(alias="device")]
    Devices(commands::device::list::ListDevicesCli),
    #[cfg(feature = "viper")]
    #[command(alias="viper-source")]
    ViperSources(commands::viper_source::list::ListViperSourceDescriptorsCli),
    #[cfg(feature = "viper")]
    #[command(alias="viper-test-run")]
    ViperTestRuns(commands::viper_test_run::list::ListViperTestRunDescriptorsCli),
    #[cfg(feature = "viper")]
    #[command(alias="viper-test-run-deployment")]
    ViperTestRunDeployments(commands::viper_run_deployment::list::ListViperRunDeploymentsCli),
}

#[derive(clap::Args)]
#[group(required=true, multiple = true)]
struct ClusterDescriptorDevices {
    #[arg(long, num_args = 0..)]
    device_names: Vec<DeviceName>,
    #[arg(long, num_args = 0..)]
    device_ids: Vec<DeviceId>,
}

#[derive(ValueEnum, Clone)]
pub enum EngineVariants {
    Docker,
    Podman,
}

#[derive(ValueEnum, Clone)]
pub enum NetworkInterfaceType {
    Ethernet,
    Can,
    Vcan,
}

#[derive(Subcommand)]
enum CreateResource {
    ClusterDeployment(commands::cluster_deployment::create::CreateClusterDeploymentCli),
    #[command(alias="cluster-configuration")]
    ClusterDescriptor(commands::cluster_descriptor::create::CreateClusterDescriptorCli),
    Peer(commands::peer::create::CreatePeerCli),
    NetworkInterface(commands::network_interface::create::CreateNetworkInterfaceCli),
    Device(commands::device::create::CreateDeviceCli),
    #[cfg(feature = "viper")]
    ViperSource(commands::viper_source::create::CreateViperSourceDescriptorCli),
    #[cfg(feature = "viper")]
    ViperTestRun(commands::viper_test_run::create::CreateViperTestRunDescriptorCli),
    #[cfg(feature = "viper")]
    ViperTestRunDeployment(commands::viper_run_deployment::create::CreateViperRunDeploymentCli),
    /// Generate a random UUID, which can be used for assigning a new ID to a resource
    Uuid,
}

#[derive(Subcommand)]
enum DescribeResource {
    #[command(alias="cluster-configuration")]
    ClusterDescriptor(commands::cluster_descriptor::describe::DescribeClusterDescriptorCli),
    Peer(commands::peer::describe::DescribePeerCli),
    Device(commands::device::describe::DescribeDeviceCli),
    #[cfg(feature = "viper")]
    ViperSource(commands::viper_source::describe::DescribeViperSourceDescriptorCli),
    #[cfg(feature = "viper")]
    ViperTestRun(commands::viper_test_run::describe::DescribeViperTestRunDescriptorCli),
}

#[derive(Subcommand)]
enum FindResource {
    Device(commands::device::find::FindDeviceCli),
}

#[derive(Subcommand)]
enum DeleteResource {
    ClusterDeployment(commands::cluster_deployment::delete::DeleteClusterDeploymentCli),
    #[command(alias="cluster-configuration")]
    ClusterDescriptor(commands::cluster_descriptor::delete::DeleteClusterDescriptorCli),
    Peer(commands::peer::delete::DeletePeerCli),
    NetworkInterface(commands::network_interface::delete::DeleteNetworkInterfaceCli),
    Device(commands::device::delete::DeleteDeviceCli),
    #[cfg(feature = "viper")]
    ViperSource(commands::viper_source::delete::DeleteViperSourceDescriptorCli),
    #[cfg(feature = "viper")]
    ViperTestRun(commands::viper_test_run::delete::DeleteViperTestRunDescriptorCli),
    #[cfg(feature = "viper")]
    ViperTestRunDeployment(commands::viper_run_deployment::delete::DeleteViperRunDeploymentCli),
}

#[derive(Subcommand)]
enum AwaitResource {
    PeerOnline(commands::wait::peer_online::WaitPeerOnlineCli),
    ClusterPeersOnline(commands::wait::cluster_peers_online::WaitPeersInClusterOnline),
}


#[tokio::main]
async fn main() -> ExitCode {
    let result = execute().await;
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let red = Style::new().red();
            eprintln!("{}", red.apply_to(error));
            ExitCode::FAILURE
        }
    }
}

async fn execute() -> Result<()> {
    let args = match Args::try_parse() {
        Ok(args) => Some(args),
        Err(error) if error.kind() == clap::error::ErrorKind::DisplayVersion => {
            let cleo_version = formatdoc! {"
                opendut-cleo\
                  {FORMATTED_VERSION}
            "};
            print!("{cleo_version}");
            println!("Fetching CARL version. Press Ctrl+C to cancel...");
            None
        }
        Err(error) => error.exit(),
    };

    let cleo_config_hide_secrets_override = config::Config::builder()
        .set_override("network.oidc.client.secret", "redacted")
        .map_err(|_| "Failed to hide CLEO secrets.")?
        .build()
        .map_err(|_| "Failed to hide CLEO secrets.")?;

    let settings = load_config("cleo", include_str!("../cleo.toml"), FileFormat::Toml, config::Config::default(), cleo_config_hide_secrets_override)
        .expect("Failed to load config"); // TODO: Point the user to the source of the error.

    let Some(args) = args else {
        return print_carl_version(&settings).await;
    };

    let mut telemetry_shutdown_handle = {
        let mut config = opendut_telemetry::logging::LoggingConfig::load(&settings)
            .map_err(|error| format!("Error while loading logging configuration: {error}"))?;

        config.log_level_default_directive = "error";
        config.log_level_override =
            if args.verbosity.is_present() {
                Some(LevelFilter::from(args.verbosity))
            } else {
                None
            };

        opendut_telemetry::initialize_with_config(
            config,
            opendut_telemetry::opentelemetry_types::Opentelemetry::Disabled,
        ).await
            .map_err(|_| "Error while initializing logging.")?
    };

    execute_command(args.command, &settings).await?;

    telemetry_shutdown_handle.shutdown();

    Ok(())
}

async fn print_carl_version(config: &config::Config) -> Result<()> {
    let version = (|| async {
        let mut carl = try_create_carl_client(config).await?;
        carl.metadata.version().await.map_err(|error| error.to_string())
    })
        .retry(
            ConstantBuilder::default()
                .with_delay(Duration::from_secs(10))
                .with_max_times(3)
        )
        .notify(|error, duration| {
            eprintln!("Request failed: {error}. Retrying in {duration:?}...");
        })
        .await
        .map_err(|error| format!("Failed to fetch CARL version after 3 retries: {error}"))?;

    let VersionInfo { name, revision, revision_date, build_date } = version;

    let carl_version = formatdoc! {"
        opendut-carl
          Version:       {name}
          Revision:      {revision}
          Revision-Date: {revision_date}
          Build-Date:    {build_date}
    "};

    print!("{carl_version}");
    Ok(())
}

async fn execute_command(commands: Commands, settings: &LoadedConfig) -> Result<()>{
    match commands {
        Commands::Setup(implementation) => {
            implementation.execute().await?;
        },
        Commands::List { resource, output } => {
            let mut carl = create_carl_client(settings).await;
            match resource {
                ListResource::ClusterDescriptors(implementation) => {
                    implementation.execute(&mut carl, output).await?;
                }
                ListResource::ClusterDeployments(implementation) => {
                    implementation.execute(&mut carl, output).await?;
                }
                ListResource::Peers(implementation) => {
                    implementation.execute(&mut carl, output).await?;
                }
                ListResource::Devices(implementation) => {
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                ListResource::ViperSources(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                ListResource::ViperTestRuns(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                ListResource::ViperTestRunDeployments(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl, output).await?;
                }
            }
        }
        Commands::Apply(implementation) => {
            let mut carl = create_carl_client(settings).await;
            implementation.execute(&mut carl).await?;
        }
        Commands::Create { resource, output } => {
            match *resource {
                CreateResource::ClusterDescriptor(implementation) => {
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                CreateResource::ClusterDeployment(implementation) => {
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                CreateResource::Peer(implementation) => {
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                CreateResource::NetworkInterface(implementation) => {
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                CreateResource::Device(implementation) => {
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                CreateResource::ViperSource(implementation) => {
                    commands::warn_viper_is_experimental();
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                CreateResource::ViperTestRun(implementation) => {
                    commands::warn_viper_is_experimental();
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                CreateResource::ViperTestRunDeployment(implementation) => {
                    commands::warn_viper_is_experimental();
                    let mut carl = create_carl_client(settings).await;
                    implementation.execute(&mut carl, output).await?;
                }
                CreateResource::Uuid => {
                    println!("{}", Uuid::new_v4());
                }
            }
        }
        Commands::GenerateSetupString(implementation) => {
            let mut carl = create_carl_client(settings).await;
            let cleo_oidc_client_id = get_cleo_oidc_client_id(settings).await;
            implementation.execute(&mut carl, cleo_oidc_client_id).await?;
        }
        Commands::DecodeSetupString(implementation) => {
            implementation.execute().await?;
        }
        Commands::Describe { resource, output } => {
            let mut carl = create_carl_client(settings).await;
            match resource {
                DescribeResource::ClusterDescriptor(implementation)=> {
                    implementation.execute(&mut carl, output).await?
                }
                DescribeResource::Peer(implementation)=> {
                    implementation.execute(&mut carl, output).await?
                }
                DescribeResource::Device (implementation)=> {
                    implementation.execute(&mut carl, output).await?
                }
                #[cfg(feature = "viper")]
                DescribeResource::ViperSource(implementation)=> {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl, output).await?;
                }
                #[cfg(feature = "viper")]
                DescribeResource::ViperTestRun(implementation)=> {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl, output).await?;
                }
            }
        }
        Commands::Delete { resource} => {
            let mut carl = create_carl_client(settings).await;
            match resource {
                DeleteResource::ClusterDescriptor(implementation) => {
                    implementation.execute(&mut carl).await?;
                }
                DeleteResource::ClusterDeployment(implementation) => {
                    implementation.execute(&mut carl).await?;
                }
                DeleteResource::Peer(implementation) => {
                    implementation.execute(&mut carl).await?;
                }
                DeleteResource::NetworkInterface(implementation) => {
                    implementation.execute(&mut carl).await?;
                }
                DeleteResource::Device(implementation) => {
                    implementation.execute(&mut carl).await?;
                }
                #[cfg(feature = "viper")]
                DeleteResource::ViperSource(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl).await?;
                }
                #[cfg(feature = "viper")]
                DeleteResource::ViperTestRun(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl).await?;
                }
                #[cfg(feature = "viper")]
                DeleteResource::ViperTestRunDeployment(implementation) => {
                    commands::warn_viper_is_experimental();
                    implementation.execute(&mut carl).await?;
                }
            }
        }
        Commands::Find { resource, output } => {
            let mut carl = create_carl_client(settings).await;
            match resource {
                FindResource::Device(implementation) => {
                    implementation.execute(&mut carl, output).await?;
                }
            }
        }
        Commands::Config => {
            println!("Active CLEO configuration: {settings:?}");
        }
        Commands::Completions { shell } => {
            let mut cmd = Args::command();
            commands::completions::print_completions(shell, &mut cmd);
        }
        Commands::Await { resource } => {
            let mut carl = create_carl_client(settings).await;
            match resource {
                AwaitResource::PeerOnline(cli) => {
                    cli.execute(&mut carl).await?;
                }
                AwaitResource::ClusterPeersOnline(cli) => {
                    cli.execute(&mut carl).await?;
                }
            };
        }
    }
    Ok(())
}


async fn try_create_carl_client(config: &config::Config) -> Result<CarlClient> {
    let host = config.get_string("network.carl.host")
        .map_err(|error| format!("Configuration should contain a valid host name to connect to CARL: {error}"))?;

    let port = config.get_int("network.carl.port")
        .map_err(|error| format!("Configuration should contain a valid port number to connect to CARL: {error}"))?;

    let ca_certs = Pem::read_from_configured_path_or_content(pem::config_keys::DEFAULT_NETWORK_TLS_CA, None, config)
        .map_err(|error| format!("Error while reading CA certificate: {error}"))?;

    let client_auth = ClientAuth::load_from_config_for_carl_connection(config)
        .map_err(|error| format!("Error while loading configuration for client authentication: {error}"))?;

    let domain_name_override = {
        let domain_name_override = config.get_string("network.tls.domain.name.override")
            .map_err(|error| format!("Configuration should contain a field for 'domain.name.override': {error}"))?;

        domain_name_override.is_empty().not().then_some(domain_name_override)
    };

    CarlClient::create(&host, port as u16, &ca_certs, &client_auth, &domain_name_override, config).await
        .map_err(|error| error.to_string())
}

pub async fn create_carl_client(config: &config::Config) -> CarlClient {
    let mut carl_client = try_create_carl_client(config).await
        .expect("Failed to create CARL client");

    let _ignore_errors = opendut_carl_api::carl::metadata::version_compatibility::log_version_compatibility_with_carl(
        VersionCompatibilityInfo {
            own_version: app_info::PKG_VERSION,
            own_name: String::from("CLEO"),
            upgrade_hint: Some(String::from(
                "You can update CLEO by downloading the newest version from the openDuT web-UI."
            )),
        },
        &mut carl_client,
    ).await;

    carl_client
}

pub async fn get_cleo_oidc_client_id(config: &config::Config) -> String {
    match config.get_string("network.oidc.client.id") {
        Ok(id) => { id }
        Err(_) => { String::from("cleoCli") }
    }
}
