# Changelog

All notable changes to this package are documented here. This project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

- Retry: a network error or `5xx` is retried only for `GET`/`HEAD`, or with an idempotency key on an endpoint that honors it (other endpoints are no longer repeated just because a key was sent). A `429` whose `Retry-After` is 10 seconds or less is waited out, for any call.
- Docs: `docs/RELIABILITY.md` states what you can rely on (versioning, contract tests, breaking changes, retry policy, rate limits, webhooks, SLA), gaps included. No code change.

## [1.0.0] - 2026-12-07

### Added
- Initial release: 95 API operations across 11 resources (SMS panel services), async on reqwest.
