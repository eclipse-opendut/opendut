use crate::{fs, workspace};
use std::path::Path;
use anyhow::Context;
use tracing::info;
use cicero::distribution::build::Target;
use crate::core::types::parsing::package::PackageSelection;
use crate::packages::carl::distribution::copy_license_json::copy_license_json;
use crate::Package;
use crate::tasks::build::BuildArgs;


const SELF_PACKAGE: &Package = &workspace::package::opendut_carl;

/// Tasks available or specific for CARL
#[derive(clap::Parser)]
pub struct CarlCli {
    #[command(subcommand)]
    pub task: TaskCli,
}

#[derive(clap::Subcommand)]
pub enum TaskCli {
    Distribution(crate::tasks::distribution::DistributionCli),
    Docker(crate::tasks::docker::DockerCli),
    Licenses(crate::tasks::licenses::LicensesCli),
    Run(crate::tasks::run::RunCli),

    DistributionBuild(crate::tasks::build::DistributionBuildCli),
    DistributionCopyDocumentation(crate::tasks::distribution::copy_documentation::DistributionCopyDocumentationCli),
    DistributionCopyLicenseJson(crate::tasks::distribution::copy_license_json::DistributionCopyLicenseJsonCli),
    DistributionBundleFiles(crate::tasks::distribution::bundle::DistributionBundleFilesCli),
    DistributionValidateContents(crate::tasks::distribution::validate::DistributionValidateContentsCli),

    /// Upload sample data to simplify debugging LEA and CLEO. Run CARL with `cargo carl` beforehand.
    /// When working with VIPER: Run CARL with `cargo carl-viper` beforehand.
    PushSamples {
        #[arg(long, default_value_t = 8000)]
        port: u16,
    },
}

impl CarlCli {
    #[tracing::instrument(name="carl", skip(self))]
    pub fn run(self, viper: bool) -> anyhow::Result<()> {
        match self.task {
            TaskCli::DistributionBuild(crate::tasks::build::DistributionBuildCli { target, build_args }) => {
                build::build_release(target, &build_args)?;
            }
            TaskCli::Distribution(crate::tasks::distribution::DistributionCli { target, build_args }) => {
                distribution::carl_distribution(target, &build_args)?;
            }
            TaskCli::Licenses(cli) => cli.run(PackageSelection::Single(SELF_PACKAGE.clone()))?,
            TaskCli::Run(cli) => {
                tracing::info_span!("lea").in_scope(|| {
                    let passthrough =
                        if cli.features.contains(&String::from("viper")) {
                            info!("Running with VIPER enabled.");
                            vec![String::from("--features=viper")]
                        } else {
                            vec![]
                        };

                    let build_args = BuildArgs {
                        release_build: false,
                        passthrough,
                    };
                    crate::packages::lea::build::build(&build_args)
                        .context("Error while building LEA for CARL distribution") //ensure the LEA distribution exists and is up-to-date
                })?;

                crate::tasks::doc::book::build()
                    .context("Error while building documentation for CARL")?;

                info!("Starting CARL. You can view the web-UI at: https://localhost:8080");
                cli.run(SELF_PACKAGE)?;
            }

            TaskCli::DistributionCopyDocumentation(cli) => {
                cli.run(SELF_PACKAGE)?;
            }
            TaskCli::DistributionCopyLicenseJson(cli) => {
                copy_license_json(cli.target, cli.skip_generate.into())?;
            }
            TaskCli::DistributionBundleFiles(cli) => {
                cli.run(SELF_PACKAGE)?;
            }
            TaskCli::DistributionValidateContents(crate::tasks::distribution::validate::DistributionValidateContentsCli { target }) => {
                distribution::validate::validate_contents(target)?;
            }
            TaskCli::Docker(cli) => {
                cli.run(SELF_PACKAGE)?;
            }

            TaskCli::PushSamples { port } => push_samples(viper, port)?,
        };
        Ok(())
    }
}

pub mod build {
    use super::*;

    pub fn build_release(target: Target, build_args: &BuildArgs) -> anyhow::Result<()> {
        crate::tasks::build::distribution_build(SELF_PACKAGE, target, build_args)
    }
}

pub mod distribution {
    use crate::tasks::{build::BuildArgs, distribution::copy_license_json::SkipGenerate};

    use super::*;

    #[tracing::instrument]
    pub fn carl_distribution(target: Target, build_args: &BuildArgs) -> anyhow::Result<()> {
        use crate::tasks::distribution;

        let distribution_out_dir = distribution::out_package_dir(SELF_PACKAGE, target);

        distribution::clean(SELF_PACKAGE, target)?;

        crate::tasks::build::distribution_build(SELF_PACKAGE, target, build_args)?;

        distribution::collect_executables(SELF_PACKAGE, target)?;

        cleo::get_cleo(&distribution_out_dir, build_args)?;
        edgar::get_edgar(&distribution_out_dir, build_args)?;
        lea::get_lea(&distribution_out_dir, build_args)?;
        distribution::copy_documentation::copy_documentation(SELF_PACKAGE, target)?;
        copy_license_json::copy_license_json(target, SkipGenerate::No)?;

        distribution::bundle::bundle_files(SELF_PACKAGE, target, build_args.release_build)?;

        validate::validate_contents(target)?;

        Ok(())
    }

    mod cleo {
        use anyhow::Context;

        use crate::tasks::distribution::bundle;

        use super::*;

        #[tracing::instrument(skip_all)]
        pub fn get_cleo(out_dir: &Path, build_args: &BuildArgs) -> anyhow::Result<()> {

            let cleo_out_dir = out_dir.join(workspace::package::opendut_cleo.name);
            fs::create_dir_all(&cleo_out_dir)?;

            let architectures = if build_args.release_build {
                crate::packages::cleo::SUPPORTED_TARGETS.to_vec()
            } else {
                vec![Target::default()]
            };

            for arch in architectures {
                crate::packages::cleo::distribution::cleo_distribution(arch.to_owned(), build_args)?;
                let cleo_build_dir = crate::tasks::distribution::out_arch_dir(arch.to_owned());

                let tar_file_name = bundle::out_file(&workspace::package::opendut_cleo, arch);

                let cleo_tar_file_name = tar_file_name.file_name().context(format!("Could not extract file name {tar_file_name:?}"))?;

                fs_extra::file::copy(
                    cleo_build_dir.join(&tar_file_name),
                    cleo_out_dir.join(cleo_tar_file_name),
                    &fs_extra::file::CopyOptions::default()
                        .overwrite(true)
                )?;
            }

            Ok(())
        }
    }

    mod edgar {
        use anyhow::Context;

        use crate::tasks::distribution::bundle;

        use super::*;

        #[tracing::instrument(skip_all)]
        pub fn get_edgar(out_dir: &Path, build_args: &BuildArgs) -> anyhow::Result<()> {

            let edgar_out_dir = out_dir.join(workspace::package::opendut_edgar.name);
            fs::create_dir_all(&edgar_out_dir)?;

            let architectures = if build_args.release_build {
                crate::packages::edgar::SUPPORTED_TARGETS.to_vec()
            } else {
                vec![Target::default()]
            };

            for arch in architectures {
                crate::packages::edgar::distribution::edgar_distribution(arch.to_owned(), build_args)?;
                let edgar_build_dir = crate::tasks::distribution::out_arch_dir(arch.to_owned());

                let tar_file_name = bundle::out_file(&workspace::package::opendut_edgar, arch);

                let edgar_tar_file_name = tar_file_name.file_name().context(format!("Could not extract file name {tar_file_name:?}"))?;

                fs_extra::file::copy(
                    edgar_build_dir.join(&tar_file_name),
                    edgar_out_dir.join(edgar_tar_file_name),
                    &fs_extra::file::CopyOptions::default()
                        .overwrite(true)
                )?;
            }

            Ok(())
        }
    }

    mod lea {
        use super::*;

        #[tracing::instrument(skip_all)]
        pub fn get_lea(out_dir: &Path, build_args: &BuildArgs) -> anyhow::Result<()> {

            crate::packages::lea::build::build(build_args)?;
            let lea_build_dir = crate::packages::lea::build::out_dir();

            let lea_out_dir = out_dir.join(workspace::package::opendut_lea.name);
            fs::create_dir_all(&lea_out_dir)?;

            fs_extra::dir::copy(
                lea_build_dir,
                &lea_out_dir,
                &fs_extra::dir::CopyOptions::default()
                    .overwrite(true)
                    .content_only(true)
            )?;

            Ok(())
        }
    }

    pub mod copy_license_json {
        use serde_json::json;
        use tracing::info;

        use crate::tasks::distribution::copy_license_json::SkipGenerate;

        use super::*;

        #[tracing::instrument(skip_all)]
        pub fn copy_license_json(target: Target, skip_generate: SkipGenerate) -> anyhow::Result<()> {

            match skip_generate {
                SkipGenerate::Yes => info!("Skipping generation of licenses, as requested. Directly attempting to copy to target location."),
                SkipGenerate::No => {
                    use workspace::package::*;
                    for package in [SELF_PACKAGE, &opendut_lea, &opendut_edgar, &opendut_cleo] {
                        crate::tasks::licenses::sbom::generate_sbom(package)?;
                    }
                }
            };

            let carl_in_file = crate::tasks::licenses::sbom::out_file(SELF_PACKAGE);
            let carl_out_file = crate::tasks::distribution::copy_license_json::out_file(SELF_PACKAGE, target);
            let out_dir = carl_out_file.parent().unwrap();

            let cleo_in_file = crate::tasks::licenses::sbom::out_file(&workspace::package::opendut_cleo);
            let cleo_out_file = out_dir.join(crate::tasks::licenses::sbom::out_file_name(&workspace::package::opendut_cleo));
            let lea_in_file = crate::tasks::licenses::sbom::out_file(&workspace::package::opendut_lea);
            let lea_out_file = out_dir.join(crate::tasks::licenses::sbom::out_file_name(&workspace::package::opendut_lea));
            let edgar_in_file = crate::tasks::licenses::sbom::out_file(&workspace::package::opendut_edgar);
            let edgar_out_file = out_dir.join(crate::tasks::licenses::sbom::out_file_name(&workspace::package::opendut_edgar));

            fs::create_dir_all(out_dir)?;
            fs::copy(carl_in_file, &carl_out_file)?;
            fs::copy(cleo_in_file, &cleo_out_file)?;
            fs::copy(lea_in_file, &lea_out_file)?;
            fs::copy(edgar_in_file, &edgar_out_file)?;

            fs::write(
                out_dir.join("index.json"),
                json!({
                    "carl": carl_out_file.file_name().unwrap().to_str(),
                    "edgar": edgar_out_file.file_name().unwrap().to_str(),
                    "cleo": cleo_out_file.file_name().unwrap().to_str(),
                    "lea": lea_out_file.file_name().unwrap().to_str(),
                }).to_string(),
            )?;

            Ok(())
        }
    }

    pub mod validate {
        use crate::fs::File;

        use assert_fs::prelude::*;
        use flate2::read::GzDecoder;
        use predicates::path;

        use crate::core::util::file::ChildPathExt;
        use crate::tasks::distribution::bundle;

        use super::*;

        #[tracing::instrument(skip_all)]
        pub fn validate_contents(target: Target) -> anyhow::Result<()> {

            let unpack_dir = {
                let unpack_dir = assert_fs::TempDir::new()?;
                let archive = bundle::out_file(SELF_PACKAGE, target);
                let mut archive = tar::Archive::new(GzDecoder::new(File::open(archive)?));
                archive.set_preserve_permissions(true);
                archive.unpack(&unpack_dir)?;
                unpack_dir
            };


            let carl_dir = unpack_dir.child(SELF_PACKAGE.name);
            carl_dir.assert(path::is_dir());

            let opendut_carl_executable = carl_dir.child(SELF_PACKAGE.name);
            let opendut_cleo_dir = carl_dir.child(workspace::package::opendut_cleo.name);
            let opendut_edgar_dir = carl_dir.child(workspace::package::opendut_edgar.name);
            let opendut_lea_dir = carl_dir.child(workspace::package::opendut_lea.name);
            let licenses_dir = carl_dir.child("licenses");
            let documentation_dir = carl_dir.child("documentation");

            carl_dir.dir_contains_exactly_in_order(vec![
                &documentation_dir,
                &licenses_dir,
                &opendut_carl_executable,
                &opendut_cleo_dir,
                &opendut_edgar_dir,
                &opendut_lea_dir,
            ]);

            opendut_carl_executable.assert_non_empty_file();
            opendut_cleo_dir.assert(path::is_dir());
            opendut_edgar_dir.assert(path::is_dir());
            opendut_lea_dir.assert(path::is_dir());
            licenses_dir.assert(path::is_dir());
            documentation_dir.child("index.html").assert_non_empty_file();

            { //validate license dir contents
                let licenses_index_file = licenses_dir.child("index.json");
                let licenses_carl_file = licenses_dir.child("opendut-carl-sbom.spdx.json");
                let licenses_edgar_file = licenses_dir.child("opendut-edgar-sbom.spdx.json");
                let licenses_cleo_file = licenses_dir.child("opendut-cleo-sbom.spdx.json");
                let licenses_lea_file = licenses_dir.child("opendut-lea-sbom.spdx.json");

                licenses_dir.dir_contains_exactly_in_order(vec![
                    &licenses_index_file,
                    &licenses_carl_file,
                    &licenses_cleo_file,
                    &licenses_edgar_file,
                    &licenses_lea_file,
                ]);

                licenses_index_file.assert(path::is_file());
                let licenses_index_content = fs::read_to_string(licenses_index_file)?;

                for license_file in [&licenses_edgar_file, &licenses_carl_file, &licenses_cleo_file, &licenses_lea_file] {
                    assert!(
                        licenses_index_content.contains(license_file.file_name_str()),
                        "The license index.json did not contain entry for expected file: {}", license_file.display()
                    );

                    license_file.assert_non_empty_file();
                }
            }

            Ok(())
        }
    }
}


fn push_samples(viper: bool, port: u16) -> anyhow::Result<()> {
    apply_samples(
        "cargo-ci-carl-push-samples.yaml",
        include_str!("cargo-ci-carl-push-samples.yaml"),
        vec![],
    )?;

    if viper {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port))?;
        let actual_port = listener.local_addr()?.port();
        let samples = include_str!("cargo-ci-carl-push-samples-viper.yaml")
            .replace("{{port}}", &actual_port.to_string());

        apply_samples(
            "cargo-ci-carl-push-samples-viper.yaml",
            &samples,
            vec![String::from("viper")],
        )?;

        host_viper_source(listener)?;
    }

    Ok(())
}

fn apply_samples(name: &str, samples: &str, features: Vec<String>) -> anyhow::Result<()> {
    let file = std::env::temp_dir().join(format!("opendut-{name}"));

    fs::write(&file, samples)?;

    crate::tasks::run::RunCli {
        features,
        passthrough: vec![String::from("apply"), file.display().to_string()],
    }
    .run(&workspace::package::opendut_cleo)?;

    Ok(())
}

fn host_viper_source(listener: std::net::TcpListener) -> anyhow::Result<()> {
    listener.set_nonblocking(true)?;

    tokio::runtime::Runtime::new()?.block_on(async {
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let app = axum::Router::new().route(
            "/viper_test_suite.py",
            axum::routing::get(|| async {
                include_str!("viper_test_suite_sample.py")
            }),
        );

        info!(
            "Hosting VIPER source at http://{}/viper_test_suite.py. Press Ctrl+C to stop.",
            listener.local_addr()?
        );

        axum::serve(listener, app).await?;

        Ok(())
    })
}
