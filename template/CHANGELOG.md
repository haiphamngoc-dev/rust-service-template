# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Project structure following hexagonal architecture.
- Health check endpoints and a greeting endpoint.
- Prometheus metrics at `/metrics` on a separate port.
- One log line per request with method, path, status and duration.
- Console log pattern with ISO 8601 time (UTC by default), level, process, thread, request id and logger.
