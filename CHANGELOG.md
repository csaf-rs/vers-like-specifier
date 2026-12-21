# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Breaking Changes

- Whitespace is no longer trimmed when parsing. Literal whitespace is rejected as an invalid character (#107)
- `Vls::from_str` no longer ignores surrounding whitespace for the empty and `*` checks: whitespace-only input
  now returns `VlsError::InvalidConstraints` instead of `VlsError::EmptyInput`, and `*` combined with whitespace
  returns `VlsError::InvalidCharacters` instead of `VlsError::ForbiddenAnyUsed`

### What's Changed

- fix: add validation while deserializing (#106)
- feat: expose `VersionString` via WASM API (#103)
- feat: add WASM API `constraints()` and `to_string()` (#101)
- refactor: make error enums cloneable (#98)
- refactor: extract / improve invalid char format function (#99)
- test: add tests for `format_invalid_characters` (#100)
- test: add `Comparator::extract_comparator` unit test (#91)
- docs: add benchmark README section (#97)
- chore: remove redundant wasm defs (#94)
- chore: exclude .github folder from crate (#95)
- build: use common build pipeline (#92)
- build(deps): bump the shared-workflows group with 6 updates (#104)
- build(deps): bump rstest from 0.28.0 to 0.29.0 (#105)

## 0.2.0 - 2026-11-15

### Breaking Changes

- Single versions are now treated as invalid by the parser, emitting a `VlsError::SingleVersionNotAllowed` when
  encountered, in alignment with the CSAF 2.1 specification (#78)
- `Vls::contains()` now works closer to the VERS spec if only equality / unequality constraints are present (#78)
- Some ergonomics / API changes:
  - `Constraint::comparator()` now returns the comparator enum by value (#83)
  - `Constraint::version_str()` was added, returning the version string as a string slice (#86)
  - `Comparator::extract_comparator`, an internal parsing helper, was removed from the API (#87)

### What's Changed

- fix: single version is invalid, contains for exact-match enumeration (#78)
- test: add vls strings from csaf test cases (#81)
- fix: oasis csaf coverage update (#82)
- fix: improve ergonomics by adding a version string convenience function (#86)
- docs: `VERS` is always in uppercase, `vls` is always in lowercase (#89)
- fix: make internal `extract_comparator` private (#87)
- fix: improve ergonomics by passing comparator enum as value (#83)
- chore: bump to 0.2.0 (#90)

## 0.1.3 - 2026-10-29

### Highlights

- feat: loosen and fix parsing (#71)
- feat: add loose contains functionality (#70)
- feat: add get single version (#73)
- chore: rename terms in docs and doc comments (#74)

### Other changes

- build(deps): bump serde from 1.0.228 to 1.0.229 (#66)
- build(deps): bump actions/setup-node from 7.0.0 to 7.1.0 (#67)
- build(deps): bump serde_json from 1.0.151 to 1.0.154 (#69)
- build(deps): bump rstest from 0.27.0 to 0.28.0 (#75)
- ci: add commit lint (#72)
- chore: bump version to 0.1.3 (#76)

## 0.1.2 - 2026-10-02

- build(deps): bump thiserror from 2.0.20 to 2.0.21 (#64)
- build(deps): bump the shared-workflows group with 5 updates (#63)
- add wasm features (#56)
- chore: bump version to 0.1.2 (#65)

## 0.1.1 - 2026-09-30

- chore: updated README and enable CI publish (#54)
- chore: bump version to 0.1.1 (#62)

## 0.1.0 - 2026-09-30

- feat: improve charset validation (#9)
- feat: improve grammar, code structure mirrors grammar (#10)
- feat: add parsing benchmark (#15)
- feat: improve error handling (#17)
- refactor: improve code quality (#18)
- feat: add README.md (#16)
- feat: add build pipeline (#20)
- feat: `*` / any / wildcard are forbidden in vls (#26)
- refactor: apply vers-spec naming changes (#28)
- build: enable dependabot for cargo and gh actions (#29)
- build(deps): bump actions/checkout from 6 to 7 (#30)
- build(deps): bump thiserror from 2.0.18 to 2.0.19 (#31)
- build(deps): bump criterion from 0.5.1 to 0.8.2 (#32)
- build(deps): bump thiserror from 2.0.19 to 2.0.20 (#38)
- Use shared composite actions for Rust CI format and lint checks (#37)
- Pin shared workflows to v1.0.0 (#39)
- Use shared CI documentation check (#40)
- Add shared Rust coverage CI job (#41)
- ci: use shared cargo publish dry-run action (#44)
- ci: use shared Rust version detection action (#46)
- chore: group shared workflows Dependabot updates (#47)
- chore(ci): pin all GitHub Actions (#52)
- build(deps): bump the shared-workflows group with 4 updates (#53)
- build(deps): bump the shared-workflows group with 4 updates (#58)
- build(deps): bump rstest from 0.26.1 to 0.27.0 (#59)
- chore: add unsafe_code forbid (#57)
- build(deps): bump the shared-workflows group with 4 updates (#60)
- fix: remove explicit equals (#43)
- rename vls to vers-like-specifier (#55)
