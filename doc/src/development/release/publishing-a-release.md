# Publishing a release

This is a checklist for the steps to take to create a release for public usage.

* [ ] Ensure the changelog is up-to-date.
* [ ] Change top-most changelog heading from "Unreleased" to the new version number and add the current date.
* [ ] Increment version number in workspace `Cargo.toml`.
* [ ] Run `cargo ci check` to update all `Cargo.lock` files.
* [ ] Increment the version of the CARL container used in CI/CD deployments (in the `.ci/` folder).
  * Compose file: `.ci/deploy/localenv/docker-compose.yml`
* [ ] If anything in `.ci/kubernetes/` changed since the last release, increment `version` in `.ci/kubernetes/charts/opendut-chart-carl/Chart.yaml`.
  Otherwise, publishing the Helm chart fails, because the chart version already exists in the registry.
* [ ] Create commit and push to `development`.
* [ ] Open PR from `development` to `main`.
* [ ] Merge PR once its checks have succeeded.
* [ ] Tag the last commit on `main` with the respective version number in the format "v1.2.3" and push the tag.


## After the release

* [ ] Increment version number in workspace `Cargo.toml` to development version, e.g. "1.2.3-alpha".
* [ ] Run `cargo ci check` to update all `Cargo.lock` files.
* [ ] Add a new heading "Unreleased" to the changelog with contents "TBD".
* [ ] Create commit and push to `development`.
* [ ] When the `release` CI/CD workflow has completed,
      announce the release on the [mailing list](https://accounts.eclipse.org/mailing-list/opendut-dev)
      and in the [chat](https://chat.eclipse.org/#/room/#automotive.opendut:matrix.eclipse.org).
