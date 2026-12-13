# Code signing policy

Free code signing for 3ibada is requested from [SignPath.io](https://about.signpath.io), with a certificate by the [SignPath Foundation](https://signpath.org). Until the application is approved, release files are not signed and Windows SmartScreen shows "Windows protected your PC" on first run (see the wiki page *Installation*).

## What is signed

Only `3ibada.exe`, built by the [Build and sign](.github/workflows/build.yml) workflow on GitHub's own Windows machines, straight from the source code in this repository. Nothing built on a personal computer is sent for signing. The build:

1. checks out the tagged commit of this repository,
2. runs `cargo test --release --locked` and `cargo build --release --locked` in `native/`, using only the crates pinned in `native/Cargo.lock`,
3. uploads the exe as a workflow artifact and submits it to SignPath,
4. checks that the signed exe has a valid Authenticode signature, then attaches it to the GitHub release.

The test-signed `.msix` and `3ibada-test.cer` on the Releases page are not covered by this policy. They use a self-made test certificate for local testing only.

## Team roles

| Role | Who |
|---|---|
| Committers and reviewers | [Oussama Elhadji (@Bosaj)](https://github.com/Bosaj) |
| Approvers | [Oussama Elhadji (@Bosaj)](https://github.com/Bosaj) |

Every signing request is approved by hand in SignPath by an approver, after checking that it comes from a published release of this repository.

All team members use multi-factor authentication on GitHub and on SignPath.

## Privacy

This program does not send any information to other networked systems unless the user asks for it or turns on a feature that needs it: prayer timetables for the chosen city, mosque photos, and adhan recordings chosen in Settings. It has no account, no analytics and no advertising. The full list of services it contacts, and what each one receives, is in the [privacy policy](PRIVACY.md).

## Third-party code

3ibada is MIT-licensed. The few libraries and assets it includes are open source; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The SignPath Foundation certificate is used only for files built from this repository's own source.

## Reporting a problem

If you find a signed file that was not built from this repository, or any other misuse of the signature, open an issue at <https://github.com/Bosaj/3ibada/issues> or report it to SignPath at <https://signpath.org>.
