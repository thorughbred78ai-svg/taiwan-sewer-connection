# Changelog

All notable changes to taiwan-sewer-connection are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]

- Homepage entry card for recently added API features (synthetic editable example, bilingual, cannot_judge labelled).

- Added POST /api/inspection/assess defect grading and repair prioritisation (human sign-off; non-MIT references excluded).
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [1.1.0](https://github.com/thorughbred78ai-svg/taiwan-sewer-connection/compare/v1.0.1...v1.1.0) - 2026-12-31

### Added

- add homepage entry card for new feature API
- inspection repair assessment (MIT-concept, human sign-off)
- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)

### Other

- remove Taoyuan City / Water Resources Bureau wording from names and READMEs
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- add demo guide, refresh screenshot and docs entry
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- add offline behaviour section
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- adopt taiwan-shared-crates service-core v0.1.0
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- *(ci)* add dependabot, matrix CI, RustSec audit and release-plz workflows
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.

- docs: demo/screenshot/docs entry strengthening (DEMO guide, refreshed screenshot).
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
