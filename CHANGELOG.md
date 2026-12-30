# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.5](https://github.com/sou1118/typdiff/compare/v0.1.4...v0.1.5) - 2026-12-30

### Added

- add `--no-preamble` to omit the markup definitions ([#50](https://github.com/sou1118/typdiff/pull/50))

### Documentation

- recommend installing with mise's packslip backend ([#43](https://github.com/sou1118/typdiff/pull/43))

### Fixed

- keep deleted blocks in document order ([#48](https://github.com/sou1118/typdiff/pull/48))
- keep the term list separator outside diff markup ([#80](https://github.com/sou1118/typdiff/pull/80))
- keep deleted equations out of the numbering ([#49](https://github.com/sou1118/typdiff/pull/49))
- keep a label on its added equation ([#47](https://github.com/sou1118/typdiff/pull/47))
- pass existing backslash escapes through escape_content ([#27](https://github.com/sou1118/typdiff/pull/27))
- treat inline equations as atomic tokens in word-level diff ([#26](https://github.com/sou1118/typdiff/pull/26))
