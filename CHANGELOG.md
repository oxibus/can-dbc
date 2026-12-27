# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [12.0.0](https://github.com/oxibus/can-dbc/compare/v11.0.0...v12.0.0) - 2026-12-27

### Added

- [**breaking**] support attribute values of node to environment variable relations ([#100](https://github.com/oxibus/can-dbc/pull/100))
- [**breaking**] add a separate message ID for `VECTOR__INDEPENDENT_SIG_MSG` ([#94](https://github.com/oxibus/can-dbc/pull/94))

### Fixed

- [**breaking**] keep fractional limits and string types of environment variables ([#97](https://github.com/oxibus/can-dbc/pull/97))
- [**breaking**] support value descriptions over `i64::MAX` ([#95](https://github.com/oxibus/can-dbc/pull/95))

### Other

- [**breaking**] remove unused API, parse fractional initial values of environment variables ([#98](https://github.com/oxibus/can-dbc/pull/98))

## [11.0.0](https://github.com/oxibus/can-dbc/compare/v10.0.0...v11.0.0) - 2026-12-27

Message IDs over 16 bits are no longer silently cut, and text is parsed with the standard `FromStr` trait.

**To upgrade from v10:**

- Replace `Dbc::try_from(text)?` with `text.parse::<Dbc>()?`. The error type is still `DbcError`.
- Look up messages with IDs over 11 bits as `MessageId::Extended`, even if the DBC file does not set the extended flag (bit 31).
- Replace the `with-serde` feature with `serde`, which is enabled by default.

### Removed

- [**breaking**] remove the deprecated `with-serde` feature, use `serde` instead ([#86](https://github.com/oxibus/can-dbc/pull/86))

### Changed

- [**breaking**] `Dbc` and `MultiplexIndicator` implement `FromStr` instead of `TryFrom<&str>` ([#92](https://github.com/oxibus/can-dbc/pull/92))

### Fixed

- [**breaking**] do not cut message IDs without the extended flag to 16 bits, which gave wrong and duplicate IDs ([#91](https://github.com/oxibus/can-dbc/pull/91))
  - IDs of 12 to 29 bits are now `MessageId::Extended`, e.g. `506855454` is `Extended(0x1e36001e)` instead of `Standard(0x1e)`. `raw()` includes the extended flag for them.
  - IDs over 29 bits are now a `DbcError::MessageIdOutOfRange` error, so files with such IDs no longer parse. The only exception is `0x40000000`, used for `VECTOR__INDEPENDENT_SIG_MSG`, which is still `Standard(0)`.
  - IDs up to 11 bits, and all IDs with the extended flag, are the same as before.

### Other

- pin the Rust version and dependencies used by CI, and let Dependabot update them ([#92](https://github.com/oxibus/can-dbc/pull/92))
- check the minimum supported Rust version only with dependencies that support it ([#92](https://github.com/oxibus/can-dbc/pull/92))
- do not test on macOS ([#93](https://github.com/oxibus/can-dbc/pull/93))
- update pre-commit hooks ([#89](https://github.com/oxibus/can-dbc/pull/89))

## [10.0.0](https://github.com/oxibus/can-dbc/compare/v9.1.0...v10.0.0) - 2026-07-15

### Added

- [**breaking**] simplify access_nodes and transmitters ([#81](https://github.com/oxibus/can-dbc/pull/81))

### Other

- update clippy, just, and other org settings ([#85](https://github.com/oxibus/can-dbc/pull/85))
- Add DBC attribute lookup methods ([#83](https://github.com/oxibus/can-dbc/pull/83))

## [9.1.0](https://github.com/oxibus/can-dbc/compare/v9.0.0...v9.1.0) - 2026-05-11

### Added

- support multiple access nodes ([#79](https://github.com/oxibus/can-dbc/pull/79))

## [9.0.0](https://github.com/oxibus/can-dbc/compare/v8.1.0...v9.0.0) - 2026-03-20

### Fixed

- parse signal min/max as `NumericValue` ([#76](https://github.com/oxibus/can-dbc/pull/76))
- ast/message_id: use 0x1FFF_FFFF (1<<29 - 1) instead of 2^29 in test ([#77](https://github.com/oxibus/can-dbc/pull/77))

## [8.1.0](https://github.com/oxibus/can-dbc/compare/v8.0.1...v8.1.0) - 2026-01-23

### Added

- add Eq and Hash derive for many types ([#74](https://github.com/oxibus/can-dbc/pull/74))

## [8.0.1](https://github.com/oxibus/can-dbc/compare/v8.0.0...v8.0.1) - 2026-01-22

### Other

- update tests, dependencies, MSRV 1.85 ([#73](https://github.com/oxibus/can-dbc/pull/73))
- [pre-commit.ci] pre-commit autoupdate ([#72](https://github.com/oxibus/can-dbc/pull/72))
- improve MSRV and snapshot testing ([#70](https://github.com/oxibus/can-dbc/pull/70))
- minor justfile fix

## [8.0.0](https://github.com/oxibus/can-dbc/compare/v7.0.0...v8.0.0) - 2025-11-14

Migrate to Pest-based parser, allowing us to parse far greater variety of the .dbc files. Add support for REL parsing.

### Added

- use AttributeDefinition for BA_DEF_REL_ ([#67](https://github.com/oxibus/can-dbc/pull/67))
- [**breaking**] parse attribute definition parts ([#22](https://github.com/oxibus/can-dbc/pull/22))
- implement rel parsing ([#64](https://github.com/oxibus/can-dbc/pull/64))
- skip serializing empty vectors in various structs ([#55](https://github.com/oxibus/can-dbc/pull/55))

### Fixed

- fix Windows CI ([#69](https://github.com/oxibus/can-dbc/pull/69))
- fix failing tests ([#66](https://github.com/oxibus/can-dbc/pull/66))
- [**breaking**] change EnvType variants: 0-int, 1-float, 2-string ([#61](https://github.com/oxibus/can-dbc/pull/61))
- [**breaking**] trim whitespace from attribute definitions ([#58](https://github.com/oxibus/can-dbc/pull/58))
- correctly feature gate default features ([#53](https://github.com/oxibus/can-dbc/pull/53))

### Other

- update parser library reference from nom to Pest
- simplify signal parsing ([#68](https://github.com/oxibus/can-dbc/pull/68))
- split the attribute_values per type ([#63](https://github.com/oxibus/can-dbc/pull/63))
- Try to parse all attributes as integer first ([#65](https://github.com/oxibus/can-dbc/pull/65))
- [**breaking**] clearer errors, stricter integer types, and API tweaks ([#62](https://github.com/oxibus/can-dbc/pull/62))
- migrate to can-dbc-pest lexer, parse many new types, parse many new .dbc tests ([#48](https://github.com/oxibus/can-dbc/pull/48))
- [**breaking**] remove getters because all fields are public ([#60](https://github.com/oxibus/can-dbc/pull/60))
- make all fields `pub` and move structs/enums to individual ast/* files ([#59](https://github.com/oxibus/can-dbc/pull/59)) ([#59](https://github.com/oxibus/can-dbc/pull/59))
- rework testing framework ([#57](https://github.com/oxibus/can-dbc/pull/57))
- [**breaking**] remove deprecated `from_str` method from `Dbc` implementation ([#50](https://github.com/oxibus/can-dbc/pull/50))
- [**breaking**] change Node to hold a single string, i.e. `nodes: Vec<Node>` ([#54](https://github.com/oxibus/can-dbc/pull/54))
- move tests to separate files ([#52](https://github.com/oxibus/can-dbc/pull/52))
- reorganize tests ([#49](https://github.com/oxibus/can-dbc/pull/49))

## [7.0.0](https://github.com/oxibus/can-dbc/compare/v6.0.0...v7.0.0) - 2025-10-19

**NOTE**: `can-dbc` has moved to the [OxiBUS](https://github.com/oxibus) GitHub org - a community developing Rust code with focus on communication in automotive and related spaces. If you are maintaining an open source Rust project in this area, consider joining us - it is always easier to maintain projects together!

### Breaking
- major struct and enum naming refactoring. See ([#45](https://github.com/oxibus/can-dbc/pull/45)) for the full list of changes.
- remove `from_slice` - use cp1252 decoder and pass in a `&str` instead ([#44](https://github.com/oxibus/can-dbc/pull/44))
- rename `DBC`→`Dbc` and feature `with-serde`→`serde` ([#42](https://github.com/oxibus/can-dbc/pull/42))

### Added

- added cp1252 decoding support ([#44](https://github.com/oxibus/can-dbc/pull/44))

### Other

- relicense as `MIT OR Apache-2.0` ([#38](https://github.com/oxibus/can-dbc/pull/38))
- update README with usage examples and license information ([#46](https://github.com/oxibus/can-dbc/pull/46))
- move tests to the end ([#43](https://github.com/oxibus/can-dbc/pull/43))
- move test files to submodule, default with serde feature ([#40](https://github.com/oxibus/can-dbc/pull/40))
- allow space after message ID ([#25](https://github.com/oxibus/can-dbc/pull/25))
- upgrade to nom 8 ([#36](https://github.com/oxibus/can-dbc/pull/36))
- clippy lints
- use `insta` to test all parsing results
- use `clap-derive` in example
- run `cargo fmt`
- bump dependencies and minor cleanup
- Simplify tests, test for other escaped characters
- Remove obsolete is_quote function
- Add support for escaped strings within comments
- Derive the Deserialize trait when serde is enabled
- consolidate docs with readme

#### CI improvements
- auto-release and `cargo deny` ([#39](https://github.com/oxibus/can-dbc/pull/39))
- update README to oxibus org ([#37](https://github.com/oxibus/can-dbc/pull/37))
- add automatic validation with precommit on CI side ([#30](https://github.com/oxibus/can-dbc/pull/30))
- modernize CI ([#33](https://github.com/oxibus/can-dbc/pull/33))

## [6.0.0](https://github.com/oxibus/can-dbc/tree/6.0.0) (2024-02-08)
- Update dependencies.
- Breaking: PR #13 and #14. Thank you @erzoe and @kistenklaus.
    Replace u32 in MessageId with enum type to raise awareness that the raw dbc message ids contain the extended bit.
    Add `MessageId.raw()` which returns the previous raw identifier including the extended id!

## [5.0.0](https://github.com/oxibus/can-dbc/tree/5.0.0) (2022-06-22)
- Add support for dbcs with [extended multiplex messages](https://cdn.vector.com/cms/content/know-how/_application-notes/AN-ION-1-0521_Extended_Signal_Multiplexing.pdf). Thank you @pbert519!
- Breaking: `fn message_multiplexor_switch` now returns `Result<Option<&Signal>, Error>` instead of `Option<&Signal>`.
          This is necessary due to the possibility of a message having multiple multiplexor switches.

## [4.0.0](https://github.com/oxibus/can-dbc/tree/4.0.0) (2021-11-15)
- Migrate from nom 4.2 to nom 7.1.
- Allow "random" order of elements in DBC. They still have to be in a block e.g. all messages or comments.
- Remove verbose error in returned error
- Return `&str` of remaining unparsed content instead of `Vec<u8>`.
- Mark `DBC::from_str` as deprecated and replace it with TryFrom::from_str

## [3.0.2](https://github.com/oxibus/can-dbc/tree/3.0.1) (2020-10-28)
- Fix: Allow trailing whitespaces in dbc. Thanks @killercup.

## [3.0.1](https://github.com/oxibus/can-dbc/tree/3.0.1) (2019-05-17)
- Fix: Allow zero time occurence of BU name
- Remove Cargo.lock file

## [3.0.0](https://github.com/oxibus/can-dbc/tree/3.0.0) (2019-11-25)
- BREAKING: Pass `MessageId`'s by value
- Cleanup clippy warnings

## [2.0.0](https://github.com/oxibus/can-dbc/tree/2.0.0) (2019-04-09)
- Change CAN message id type from `u64` to `u32`.
- Update dependencies

## [1.1.0](https://github.com/oxibus/can-dbc/tree/1.1.0) (2019-01-18)
- Add optional feature `with-serde` and derive Serialize for structs and enums.

## [1.0.1](https://github.com/oxibus/can-dbc/tree/1.0.1) (2019-01-15)

### dbcc
- Add first version of dbc to rust compiler

### can-dbc
- Fix plain attribute definition
- Replace singlespace with multispace seperators (less strict)
- Allow multiple signal groups in DBC document
- Accept signal-less messages
- Accept lists in message transmitters
- Lists may now be empty
