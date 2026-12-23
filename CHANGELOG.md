# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Scaffold following hexagonal architecture, with health checks and a greeting endpoint.
- Prometheus metrics at `/metrics` on a separate port.
- One log line per request with method, path, status and duration.
- Console log pattern with ISO 8601 time (UTC by default), level, process, thread, request id and logger.
- `just new-module` to create a module with a ready directory structure.
- `just release` to prepare a version in `CHANGELOG.md`.
- CI for GitHub Actions and GitLab CI.
