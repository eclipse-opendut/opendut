# Changelog

Notable changes to this project are documented in this file.  
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

When upgrading between versions of CARL, do not skip versions,
since migrations are only provided from one version to the next.
Always create a database backup before upgrading CARL.

## Unreleased

### Added
* VIPER / CARL / EDGAR:
  * Pre-fetch VIPER test source code in CARL when a test run deployment is created and pass compilation/instantiation errors through to LEA/CLEO.
  * Added `ViperRunManager` in EDGAR to execute VIPER test runs with `ViperTestParameters` passed from CARL and log test results.
  * Wait for the target peer to be online before running a VIPER test.
* LEA:
  * Added device tagging (`DeviceTagInput`) and display device tags when configuring clusters.
  * Added peer selection tab to `ViperTestConfigurator` (replacing cluster selection) and display the selected peer in `ViperTestOverview`.
  * Added ability to duplicate VIPER test descriptors (`ViperTestRuns`).
  * Disable the cluster `DeployToggle` when adding a new cluster or when a cluster cannot be deployed due to blocked peers (with a clickable peer link in the tooltip).
  * Show explanatory tooltips when a peer, cluster, VIPER source, or VIPER test cannot be saved.
* THEO:
  * Added `cargo theo testenv audit` subcommand to list resolved Localenv container images and scan them for vulnerabilities using Trivy.
* Documentation:
  * Added chapters on configuring authentication, mTLS, hardware setup examples, EDGAR monitoring dashboard troubleshooting, and the Localenv vulnerability scanner.
* CARL, CLEO, EDGAR: Restrict access of EDGAR to the edge API (peer messaging broker) via OAuth scopes.
  Two new Keycloak client scopes are introduced: `opendut-admin-api` (for CLEO and LEA) and `opendut-edge-api` (for EDGAR).
  CARL enforces the required scope on each gRPC endpoint at startup.
  Existing EDGAR and CLEO clients registered before this change are automatically migrated on the next CARL startup.
  (Thanks to [@sdv-infy](https://github.com/sdv-infy)!)
* CARL:
  * Serve the openDuT documentation, which is now bundled into the CARL release archive.
  * Refuse to delete a peer which is used by a VIPER test.
  * Return structured errors when retrieving or listing cluster descriptors, cluster deployments, cluster peer states and devices, and when generating peer and CLEO setups.
* CLEO:
  * Added commands to create, list, describe and delete VIPER sources, VIPER test runs and VIPER test run deployments (requires the `viper` feature).
  * Added support for VIPER source and VIPER test run descriptors in `cleo apply`.
  * Show CARL's version when calling `opendut-cleo --version`.
* LEA:
  * Added a link to the documentation in the sidebar.
  * Added editing of network interfaces in the `PeerConfigurator`.
  * Disable deleting a network interface while it is in use.
  * Display CARL's error messages in all views when a request fails.
  * Show a tooltip when a peer or VIPER source cannot be deleted because it is used by a VIPER test.
  * Added help texts describing openDuT concepts to the overview and configurator views.
  * Redesigned the About page (including a button to copy the revision) and the user profile page.
  * Show loading states when triggering cluster and VIPER test run deployments and when duplicating a VIPER test.
  * Redirect resource and configure URLs to the general configuration page.
* Release archives now include SBOM files, and LEA uses SPDX files to display licenses.
* `cargo-ci`:
  * Added `cargo edgar` command for running EDGAR locally.
  * Added `cargo ci carl-viper push-samples` to apply VIPER sample descriptors and host a sample test suite.

### Fixed
* CARL:
  * Enforce `exp` claim validation on OIDC bearer access tokens in CARL's gRPC authentication interceptor, with configurable clock-skew leeway (`network.oidc.validation.leeway.seconds`, default `60`, allowed `0`–`300`).
  * Share the JWK cache across gRPC requests and make its TTL configurable (`network.oidc.jwk.cache.ttl.seconds`, default `600`, allowed `10`–`86400`). CARL refuses to start if either value is out of range.
  * Reject malformed `authorization` headers (missing space, empty token, non-`Bearer` scheme, or extra spaces) with `UNAUTHENTICATED` instead of panicking.
  * Store an empty peer location as unset instead of an empty string.
* CARL / Localenv: Fixed the CARL Docker healthcheck to use mTLS client certificates when mTLS is enabled and documented the mTLS setup. (Thanks to [@sdv-infy](https://github.com/sdv-infy)!)
* EDGAR / NetBird:
  * Disabled NetBird DNS management (`--disable-dns`) during `netbird up`.
  * Disabled NetBird lazy connections (`NB_LAZY_CONN=off`) so peer WireGuard tunnels are always established eagerly.
* LEA:
  * Fixed a reactivity bug when deploying and undeploying a cluster.
  * Fixed warnings caused by using reactive signals outside a reactive tracking context.
  * Fixed components re-rendering after an access token refresh.
  * Fixed the URL input field of the VIPER source configurator re-rendering after every keystroke.
* CLEO:
  * Fixed the output of `describe cluster-descriptor`.
  * Display errors instead of panicking when serializing output or reading a file fails.
* `viper-py`: Adapted assertion failure error messages to match CPython.
* `cargo-ci`:
  * Propagate non-zero exit codes when running sub-packages (e.g. `cargo cleo`).
  * Fixed interactive commands not printing `stdout`.
* Security / Dependencies:
  * Updated Keycloak in Localenv to version `26.8.4` (from `26.2.5` in openDuT `v0.10.2`), addressing numerous security vulnerabilities fixed across Keycloak [26.8.1](https://github.com/keycloak/keycloak/releases/tag/26.8.1), [26.8.2](https://github.com/keycloak/keycloak/releases/tag/26.8.2), [26.8.3](https://github.com/keycloak/keycloak/releases/tag/26.8.3), and [26.8.4](https://github.com/keycloak/keycloak/releases/tag/26.8.4), including:
    * [CVE-2026-127227](https://nvd.nist.gov/vuln/detail/CVE-2026-127227) (fixed in `26.8.3`): Critical account takeover in identity provider broker login flows, allowing an attacker with a valid brokered account to log in as any local user (including realm administrators) without their password or MFA.
    * [CVE-2026-18963](https://access.redhat.com/security/cve/cve-2026-18963) (fixed in `26.8.1`): Critical unauthenticated account takeover via reset-credentials flow bypass (not exploitable in openDuT's default configuration where password reset is disabled).
    * Additional authentication, OIDC, PKCE, and Dynamic Client Registration security fixes in `26.8.2`–`26.8.4` (including `CVE-2026-114461`, `CVE-2026-125652`, `CVE-2026-133221`, `CVE-2026-133434`, and `CVE-2026-109081`).
    * Updating Keycloak to `26.8.4` is **urgent** if you have configured an upstream Identity Provider (IdP brokering) or enabled password reset, and recommended for all deployments. If you cannot update openDuT right away, you can update Keycloak separately using the updated deployment scripts (ensuring the `kc-admin-api` scope is assigned as noted below).
  * Adapted Keycloak provisioning and CARL OIDC client configuration for Keycloak `26.8.2`+ breaking changes:
    * Assigned the built-in `kc-admin-api` client scope to `opendut-carl-client` (realm `opendut`) and `netbird-backend` (realm `netbird`), and configured CARL to request `kc-admin-api` by default. Operators managing Keycloak externally must assign the `kc-admin-api` scope to these service-account clients before upgrading Keycloak to `26.8.2` or newer.
    * Disabled `fullScopeAllowed` on provisioned Keycloak clients, added an explicit `account` audience mapper to the `roles` client scope in the `opendut` realm, and configured explicit role scope mappings for clients requiring realm or client roles (`opendut-carl-client`, `opendut-lea-client`, `netbird-backend`).
    * Checked HTTP response status codes in `RegistrationClient` (`opendut-auth`) before deserializing Keycloak Admin REST API responses so `401`/`403` errors are surfaced clearly.
  * Updated Localenv container images (`postgres:14.24`, `traefik:v3.7.16`, `prometheus:v3.15.1`, `tempo:2.10.10`, `loki:3.6.19`, `alloy:v1.21.2`, `opentelemetry-collector-contrib:0.163.2`, `grafana:12.4`) to address reported CVEs.
  * Updated Rust dependencies (`wasmtime`, `rustls`, `rustls-webpki`, `webpki-root-certs`, `h2`, `crossbeam-epoch`, `tokio`, `cookie`, `url`, `libz-sys`, `pulldown-cmark`, `pin-project-lite`) to address RustSec advisories, a yanked crate version and the eMudhra/emSign CA distrust.

### Changed
* Updated NetBird to version `0.81.3` and disabled GeoLite database updates in NetBird Management.
* Updated Rust toolchain to `v1.97.1`.
* LEA: Refactored configurator breadcrumbs to display `"Configure ..."` instead of raw resource IDs.
* LEA: Reworked the network interface list in the `PeerConfigurator` (sorted by kind and name, toggles for network type and CAN FD, CAN settings merged into one column).
* CLEO: Changed the table output of `list devices` to `Name | ID | NetworkInterface | Tags` and of `list cluster-deployments` to `Name | ClusterId | Status`.
* Peer, cluster and VIPER test names may now be a single character long.
* VIPER: Test suite identifiers may now be up to 64 characters long.
* VIPER: Boolean test parameters now always require a default value.

### Removed
* Removed the legacy `Executor` feature from openDuT (replaced by VIPER) along with the `nginx-webdav` container from Localenv and Testenv.

### Breaking changes

#### When upgrading the backend

* CARL now logs to `stderr` instead of `stdout` (`logging.pipe.stream` in `carl.toml`). Adjust log collection if it only captures `stdout`.
* Keycloak is upgraded from `26.2.5` to `26.8.4`. When Keycloak is managed externally, assign the `kc-admin-api` client scope as described under "Security / Dependencies" above.
* VIPER (only with the `viper` feature enabled): VIPER test runs now target a peer instead of a cluster.
  VIPER test runs persisted by previous versions cannot be loaded and need to be recreated.

#### When upgrading EDGAR

* EDGAR now logs to `stderr` instead of `stdout`. Adjust log collection if it only captures `stdout`.

Contributors:
[@Dr-Eckig](https://github.com/Dr-Eckig),
[@mbfm](https://github.com/mbfm),
[@sdv-infy](https://github.com/sdv-infy)
[@reimarstier](https://github.com/reimarstier),

## [v0.10.2] - 2026-06-11

### Fixed

* CARL, EDGAR: CAN connections between peers were broken due to a port assignment error
  In v0.10.0, the clients used the leader port instead of the common follower port for the connection.
  In v0.10.1, the leader and follower peer were configured with the leader port instead of each follower's port. Only two peers in a cluster could work with CAN.
* Localenv: Keycloak now waits until its database is healthy before starting, rather than only waiting for the container to have started.

### Changed

* CARL API: The `CanConnection` protobuf message now uses a single `port` field, replacing the former `remote_port` and `local_port` fields.
  Both fields always held the same value (the follower's assigned port), so the split was redundant and was the root cause of the bug above.
  The old `local_port` field (proto field 4) is kept as deprecated for one release cycle to allow rolling upgrades between CARL and EDGAR instances.
* Localenv: CARL is now accessible via the `opendut.local` domain, running behind the reverse proxy like the other services. (Thanks to [@sdv-infy](https://github.com/sdv-infy)!)
* Localenv: The CAN ping test script now exits with a non-zero error code on failure, making it usable in automated tests.


## [v0.10.1] - 2026-06-03

### Fixed
* Connections via CAN should work again, at least with two peers, after fixes for two issues:
  * <https://github.com/eclipse-opendut/opendut/pull/494>
  * <https://github.com/eclipse-opendut/opendut/issues/518>
* EDGAR: Don't use the operating system's certificate management anymore, making EDGAR more portable across distributions.
* LEA has been made about 1/3 smaller to improve loading times.

## Added
* LEA can now optionally display a footer.
* LEA now allows deploying a cluster from the configuration view.
* LEA now shows a message when a list contains no elements.

New contributors:
[@mohammadp1001](https://github.com/mohammadp1001),
[@raihhann](https://github.com/raihhann),
[@likhithst](https://github.com/likhithst),
[@sdv-infy](https://github.com/sdv-infy)


## [0.10.0] - 2026-04-02

### Added
* Added option to start the localenv with [mTLS client authentication](https://opendut.eclipse.dev/book/development/testenv/advanced.html#enable-client-authentication):
  * Added client certificates that are generated during provisioning
  * THEO: Added file locations to look for docker compose override files.
  * Added _optional_ docker compose configuration files to enable mTLS.
* CARL is now able to check client certificates for mutual authentication.
* EDGAR now has experimental support for being run in Docker container. See: <https://opendut.eclipse.dev/book/user-manual/edgar/docker.html>
* EDGAR Setup now has a flag `--log-file=/path/to/file.log` which can be used to set where logs should be written to.
  It can also be set to `-` to write logs to stderr.
* LEA: Configuration errors are now highlighted in the tab selector when configuring peers or clusters.
* LEA: A health indicator has been added into peer and cluster configuration views (not just the overview lists).
* LEA: Show current deployment state in tooltip on toggle for deploying cluster.
* LEA: Display the Peer name when selecting devices for a Cluster.

### Fixed
* CARL was intended to be run behind reverse proxy (traefik) that is doing mutual authentication.
  Due to connection drops seen at the peer side we changed from an HTTP traefik router to a TCP router.
  Unfortunately, this bypassed the client certificate checks in traefik and exposed CARL directly.
  Support for mTLS in CARL was therefore added directly. Release `0.9.0` did not check client certificates in CARL.
* It is now possible to load multiple certificate authorities.
* The monitoring dashboard is now working again.
* Added volume for prometheus (metrics database).
* Recent NetBird management enforces [encryption key with certain length](https://github.com/netbirdio/netbird/issues/5063). 
  This breaks the Localenv deployment during an update. Provisioning scripts were updated to generate a compliant key,
  but if you have an existing deployment, you need to update the key manually. See the Breaking Changes section below for instructions.
* LEA: Table rows are now clickable across the whole surface.

### Changed
* EDGAR: The NetBird client is now spawned as a subprocess rather than a SystemD service, in preparation for running EDGAR in a container.
* EDGAR now runs under the root user by default, to make the NetBird subprocess work. See [issue #487](https://github.com/eclipse-opendut/opendut/issues/487).
* EDGAR: Attempt reconnects to CARL upon interrupted connection instead of terminating/restarting the entire process.
* Localenv peer network was separated from the backend network. Separate Docker networks ensure peers connect to the backend as they would when deployed next to a test bench.
* Added logging to stdout during Telemetry startup. Previously, no messages were shown during startup until configuration phase passed the OpenTelemetry stack.
* Updated the telemetry stack to the latest versions.
* Update NetBird to version 0.64.5.

### Removed
* EDGAR cannot be setup in unmanaged mode anymore.
  This was virtually unsupported for a long time already and now diverged too much from managed mode, so that we decided to remove it.
* Removed NetBird dashboard from localenv deployment.

### Breaking changes

#### When upgrading EDGAR

* EDGAR now runs NetBird as a subprocess, so before upgrading, run `sudo systemctl disable --now netbird` to remove the SystemD service for it.

#### When upgrading the backend

* Deleting the old volumes of the telemetry stack is required to avoid any conflicts. Stop the docker containers and delete the volumes:
  ```shell
  docker volume rm opendut_grafana-storage opendut_loki-data opendut_tempo-data
  ```
* Update NetBird datastore encryption key in the localenv deployment:
  ```shell
  docker compose -f .ci/deploy/localenv/docker-compose.yml --env-file .ci/deploy/localenv/.env.development run --name opendut-update-secret --entrypoint="" -d provision-secrets sleep infinity
  docker exec -ti opendut-update-secret bash
  
  NETBIRD_DATASTORE_ENC_KEY=$(openssl rand -base64 32)
  sed -i "s#NETBIRD_DATASTORE_ENC_KEY=.*#NETBIRD_DATASTORE_ENC_KEY=$NETBIRD_DATASTORE_ENC_KEY#" /provision/.env
  exit # leave container shell

  # copy secret to file on host
  docker cp opendut-update-secret:/provision/.env .ci/deploy/localenv/data/secrets/.env
  
  docker kill opendut-update-secret
  docker rm opendut-update-secret
  ```

New contributors: [@Morris-Zin](https://github.com/Morris-Zin)


## [0.9.0] - 2025-12-19

### Added
* openDuT can now be run with mTLS client authentication.
  Mind that NetBird is currently excluded from this, as it does not implement mTLS support.
* The openDuT backend containers can now be run on ARM64.
* EDGAR: Persist into configuration file when configuration values are set via environment variables during EDGAR Setup.
* LEA: Show for each UI tab when there are configuration errors within.
* Certificates and keys are now loaded in a consistent fashion, allowing more flexible configuration.  
  For more details, see: <https://opendut.eclipse.dev/book/user-manual/configuration.html#tls-certificates>

### Changed
* Replace Coturn with NetBird Relay server.
  The relay server uses port 443, making the openDuT backend fully hostable with just port 443 exposed.
  Remove `opendut-netbird-coturn` container when upgrading.

### Breaking changes
* Update NetBird to version 0.60.2.
* CARL-API: Change NetBird SetupKey from UUID to String.

* The LocalEnv deployment requires the following new environment variables, with their defaults specified here:
  ```sh
  OPENDUT_DOMAIN_NETBIRD_RELAY="netbird-relay.opendut.local"
  OPENDUT_CARL_NETWORK_TLS_SERVER_AUTH_CA="${OPENDUT_CERT_CA_PATH}"
  OPENDUT_NETBIRD_RELAY_NETWORK_TLS_CERTIFICATE="${SHARED_CERTS_UNENCRYPTED}/${OPENDUT_DOMAIN_NETBIRD_RELAY}.pem"
  OPENDUT_NETBIRD_RELAY_NETWORK_TLS_KEY="${SHARED_CERTS_UNENCRYPTED}/${OPENDUT_DOMAIN_NETBIRD_RELAY}.key"
  ```
* Create new NetBird relay certificate. Execute the following commands in the opendut repository on the target host:
  ```sh
  echo NETBIRD_RELAY_AUTH_SECRET="$(pwgen 32)" >> .ci/deploy/localenv/data/secrets/.env

  DOCKER_CONTAINER_ID=$(docker compose --file .ci/deploy/localenv/docker-compose.yml --env-file .ci/deploy/localenv/.env.development run --entrypoint="sleep 10000" --name opendut-netbird-migration --detach --rm provision-secrets)
  docker exec -ti $DOCKER_CONTAINER_ID bash
  [ -n "$OPENDUT_DOMAIN_NETBIRD_RELAY" ] && /scripts/generate-certificate.sh "${OPENDUT_DOMAIN_NETBIRD_RELAY}" || echo "Missing environment variable"
  docker kill $DOCKER_CONTAINER_ID
  ```


## [0.8.0] - 2025-11-20

### Added
* VIPER: Initial code for a test execution engine has been included.  
  It evaluates Python syntax and runs in a sandboxed environment.
  An initial CLI and basic testing capabilities have been included, which allow for running scripts locally.
  The next steps are to integrate it into openDuT itself, to allow sourcing test code, parametrizing it in LEA & CLEO and finally execute test runs in EDGAR.  
  See [issue #357](https://github.com/eclipse-opendut/opendut/issues/357) for more information. 
* Localenv: Allow to overwrite domain names (`.opendut.local`) by setting the Ansible inventory variable `opendut_compose_environment_config`.
* Network interfaces can now be configured explicitly as VCAN.  
  VCAN interfaces will be auto-created, if they are missing on the target device.
* EDGAR: Introduced `opendut-edgar setup logs` command for printing the setup logs.
* EDGAR: `opendut-edgar setup managed` can now read the Setup-String from stdin and does so when nothing is specified as argument,
  as well as with the environment variable `OPENDUT_EDGAR_SETUP_STRING`.
* EDGAR: There is a new expert flag `--skip-can-setup` for the EDGAR Setup for hardware where installing CAN support is not possible.
* EDGAR: A troubleshooting guide was added into the documentation: <https://opendut.eclipse.dev/book/user-manual/edgar/troubleshooting.html>
* EDGAR: Enable Setup plugin support on ARM32.
* LEA: Show name of Peer or Cluster in the title of the respective configuration views.
* LEA: Rework top bar to include openDuT logo, navigation buttons and a display for the logged-in user.
* LEA: The hamburger menu now highlights the selected page.
* LEA: Browser tabs now show a favicon and more useful titles, allowing the tabs to be distinguished.
* LEA: Clusters are now deployed by flipping a toggle switch, which also shows the currently requested state.
  This frees up the traffic light from showing the actual cluster health, once we implement that.
* LEA: There is now a delete-button in the overviews for Peers and Clusters.
* CLEO: It is now possible to control the log level by passing multiple `--verbose` flags.

### Fixed
* Increased the default MTU to 1542 Bytes to allow a VLAN tag by default.
* LEA: Fix cluster configuration being reset when switching between UI tabs, while editing an already-saved cluster.
* EDGAR: Setup now works when started from the already-installed EDGAR binary. 
  This allows easily connecting the EDGAR to a different CARL. 
  See [issue #373](https://github.com/eclipse-opendut/opendut/issues/373).
* It is now possible to control the log level of openDuT code via the environment variable `OPENDUT_LOG`, as intended.
* CLEO: When specifying a peer via `opendut-cleo apply`, the `tags` heading is now optional when the device has no tags.

### Changed
* We use a newer database format.
  When running the new version of CARL for the first time, it will upgrade the database format.
  Be sure to create a database backup before upgrading, as you should anyways.
* EDGAR: When a peer joins or leaves the cluster, the connections between the other peers are not anymore recreated,
  which avoids potentially problematic network interrupts.
* EDGAR: Rename service user from `opendut` to `opendut_service`.
* Localenv: Set retention of logs/metrics/traces to 7 days by default (168h). Definition of retention in days is not yet possible due to Grafana Tempo.
  This can be increased by setting Ansible inventory variable `OPENDUT_TELEMETRY_RETENTION_TIME=336h`.
* Testenv: Utilizes the containers of the localenv deployment now.
  * All names in testenv were changed to end with `.opendut.local`.
  * Old testenv passwords are no longer valid. New passwords are now generated and loaded from `./.ci/deploy/localenv/data/secrets/.env`.
  * Destroying the testenv will reset the passwords.
  * Containers belonging to the localenv are started at boot due to docker restart policy.
  * Migration: Destroy old opendut-vm: `cargo theo vagrant destroy` and re-create with `cargo theo vagrant up`.

### Breaking changes

#### CARL API changes
The CARL API (grpc + protobuf) has breaking changes:
* Renamed `opendut.types` to `opendut.model`. This affects all clients using the protobuf definitions.
* Renamed field `target` to `target_state` in `PeerConfigurationParameter` message to better distinguish from the `detected_state` field sent by EDGAR.

#### Updated authentication method for NetBird
The authentication method for NetBird has been changed to OAuth with API token creation. The following setting indicates this: `OPENDUT_CARL_VPN_NETBIRD_AUTH_TYPE=oauth-create-api-token`.
This is only supported with a new CARL version. Don't forget to update the CARL version in your deployment.
```shell
OPENDUT_CARL_IMAGE_VERSION=0.8.0
```

#### Localenv deployment changes
There are breaking changes in the Localenv deployment. Please read the instructions below to update your Localenv deployment.
* Stop the Localenv deployment:
```shell
cd /data/opendut
docker compose -f .ci/deploy/localenv/docker-compose.yml down
```
* Update Git repository:
```shell
git checkout development
git pull
```
* Rename environment variable `OPENDUT_USER_OPENDUT` to `OPENDUT_USER_OPENDUT_PASSWORD` in the Docker volume. 
Update the `.env` file in the Docker volume `opendut_provision-secrets-data`:
```shell
docker volume inspect opendut_provision-secrets-data | jq -r .[0].Mountpoint  #shows directory with .env file
vim /var/lib/docker/volumes/opendut_provision-secrets-data/_data/.env         #edit this .env file
```
* Update secrets on host:
```shell
rm -rf .ci/deploy/localenv/data/secrets/  # remove old secrets
docker compose --file .ci/deploy/localenv/docker-compose.yml --env-file .ci/deploy/localenv/.env.development up --build provision-secrets
docker cp opendut-provision-secrets:/provision/ .ci/deploy/localenv/data/secrets/
# ensure this yields the correct passwords
cat .ci/deploy/localenv/data/secrets/.env
```

* The Docker network was renamed from `local` to `opendut_local`. This requires deleting the old network.
```shell
docker network ls
docker network rm local
```
* Restart the localenv deployment
```shell
docker compose -f .ci/deploy/localenv/docker-compose.yml --env-file .ci/deploy/localenv/data/secrets/.env --env-file .ci/deploy/localenv/.env.development up --detach
```

## [0.7.0] - 2025-06-25

### Breaking Changes
* The ClusterConfiguration has been renamed to ClusterDescriptor for consistency. (The user *describes* what they want.)

### Added
* CARL: A CLI has been added for viewing the contents of the database.
* CLEO now has a `--verbose` flag to enable more detailed logging.
* CARL, EDGAR and CLEO now log when there's version incompatibilities between them.

### Changed
* Localenv: opendut-carl-postgres container removed, might need manual removal when updating.
* CLEO: Deleting a resource which doesn't exist does not anymore produce an error code. 
  If you need the previous behaviour, use the `--error-when-missing` flag.
* EDGAR: No longer re-creates the peer network configuration in case one peer in the cluster comes back online. [#343](https://github.com/eclipse-opendut/opendut/issues/343)

* Monitoring: Scraping logs of Docker containers is now done with Grafana Alloy, since Promtail has been deprecated. (Thanks to [@brtmax](https://github.com/brtmax)!)
```shell
# ensure you remove the old promtail container
docker stop opendut-promtail
docker rm opendut-promtail
```
* Updated keycloak version in testenv and localenv to version `26.2.5`. Backup of the keycloak database is recommended.

### Fixed
* The web-UI now shows peers, clusters and devices sorted by name.
* Deleting clusters in the web-UI works again.
* Resolved issue where the telemetry logs were not transmitted because a lock on the Confidential Client could not be acquired. [#347](https://github.com/eclipse-opendut/opendut/issues/347)

New contributors: [@brtmax](https://github.com/brtmax)


## [0.6.0] - 2025-04-22

### Breaking Changes
* The database backend was swapped out for a Key-Value Store.  
  Before upgrading, create a backup. Then run the following on the target host within the openDuT repository:
  ```sh
  git fetch
  git checkout v0.6.0

  docker stop opendut-carl

  export OPENDUT_REPO_ROOT=$(git rev-parse --show-toplevel)
  docker compose --file ${OPENDUT_REPO_ROOT:-.}/.ci/deploy/localenv/docker-compose.yml --env-file ${OPENDUT_REPO_ROOT:-.}/.ci/deploy/localenv/data/secrets/.env run --env OPENDUT_CARL_POSTGRES_MIGRATION=true --env OPENDUT_CARL_IMAGE_VERSION=0.6.0 carl
  ```
  Then trigger a rollout as normal. If you're using the Ansible deployment, make sure to increment the version there before doing so.

  If you plan to upgrade to a future/newer version, you cannot skip upgrading to v0.6.0 as the migration code is only contained herein.

### Added
* Localenv: Add environment variable `OPENDUT_CARL_IMAGE_VERSION` to override the CARL image in use.
* When a user deletes a peer that is still connected, the peer will be disconnected.
* CLEO now offers to await the online status of a set of peers with the `await` command.

### Fixed
* Updating a cluster descriptor does not anymore remove its deployment status.
* Fixed deleting peer group and setup key in the API for NetBird.
* THEO: The test environment is now destroyed at the end, allowing subsequent runs.


## [0.5.1] - 2025-02-28

### Added
* Backups include PKI and other credentials now
* Backups include NetBird Management database now

### Fixed
* The web-UI now loads much faster when there are many peers.
* CLEO now outputs network interfaces as a list when running `opendut-cleo list peers --output=json`.
* Localenv deployment provisioning scripts persist PKI secrets on host now.


## [0.5.0] - 2025-02-12

### Added
* Automation of the backend and edge rollout.
* Automation of database backups.

### Changed
* Major upgrade of frontend framework and clean-up of authentication flow.

### Fixed
* The monitoring dashboard now shows data from all services.
* Logs from third-party libraries don't get filtered out anymore.


## [0.4.0] - 2024-12-20

<details>
<summary>Breaking Changes</summary>

* The LocalEnv deployment now uses different volume names.
  Make sure to back up your database and restore the backup after the upgrade.
</details>

### Added
* CLEO now comes with a new subcommand `opendut-cleo apply`. 
  You may load cluster and peer configurations from a YAML file, similar to how resources are loaded with `kubectl apply` in Kubernetes. 
  For more information, see [Applying Configuration Files](https://opendut.eclipse.dev/book/user-manual/cleo/commands.html#applying-configuration-files).

* A monitoring dashboard is now available in the deployment environment at `https://monitoring.opendut.local`.

### Fixed
* A major upgrade of the networking libraries has been completed.  
  This affects HTTP and gRPC, server- and client-side usage, as well as the OpenTelemetry monitoring.

* CARL does not anymore send duplicate Executor and Ethernet bridge name configurations to EDGAR when re-deploying a cluster.  
  This may have caused EDGAR to repeatedly delete and recreate these.


## [0.3.1] - 2024-11-15

### Fixed
* Restarting EDGAR while a cluster is deployed doesn't lead to an invalid state anymore.
* CARL doesn't forget about Ethernet bridges and executors anymore, when sending the configuration to a reconnecting EDGAR.
* EDGAR Setup now loads plugins correctly.


## [0.3.0] - 2024-10-28

<details>
<summary>Breaking Changes</summary>
* The API for listing peers on the PeerMessagingBroker has been removed.
</details>

### Added
* CARL can now persist its state into a database.
* EDGAR Setup now has support for plugins, which can perform hardware- or use-case specific setup tasks.

### Changed
* EDGAR Setup now prompts whether to overwrite a mismatched configuration, when used interactively.
* The NetBird server and client was updated to 0.28.9.

### Fixed
* EDGAR Service does not require root permissions anymore, if CAN is not used.

### Known Issues
* Stopping an EDGAR that has a cluster deployed, does not undeploy the cluster, therefore blocking other EDGARs in the cluster.


## [0.2.0] - 2024-09-10

<details>
<summary>Breaking Changes</summary>

### CARL API
* The API for listing peers on the PeerMessagingBroker is now marked as deprecated.

### Operations

* An additional configuration value needs to be passed to CARL. You can do so, for example, via environment variable:
```
OPENDUT_CARL_NETWORK_OIDC_CLIENT_ISSUER_ADMIN_URL=https://keycloak/admin/realms/opendut/
```
The value has to be your Keycloak's Admin URL.

* The environment variable for the Keycloak database's password was renamed from `POSTGRES_PASSWORD` to `KEYCLOAK_POSTGRES_PASSWORD`.
* An additional password environment variable needs to be provided called `CARL_POSTGRES_PASSWORD`.
</details>

### Added
* CARL can now require clients to be authenticated.
* A download button for CLEO and EDGAR has been added in the LEA web-UI.
* LEA and CLEO show when a peer or device is already used in a cluster.
* You can now configure frequently used CAN parameters in LEA and CLEO.
* Setup-Strings can now be copied to the clipboard in LEA.

### Changed
* The health of Clusters marked as deployed is now displayed as yellow in LEA.  
  This is to reflect that determining the actual cluster state is not yet implemented.
* It's not anymore possible to configure deployment of a peer into two clusters.  
  This was never supported to begin with, but the UIs didn't prevent it.
* Various quality-of-life improvements.

### Fixed
* Generating a Setup-String now works for peers which had previously been set up.


## [0.1.0] - 2024-06-05

### Added
* Client credentials added to peer setup

<details>
<summary>Development</summary>

### Test environment
Notable changes to the test environment are documented in this section.
Changes to the test environment may require re-provisioning the virtual machine.

#### Added
* New administrative privileges for keycloak client opendut-carl-client
* Added linux-generic package to opendut-vm (keeps vcan module up-to-date when kernel is updated)
</details>
