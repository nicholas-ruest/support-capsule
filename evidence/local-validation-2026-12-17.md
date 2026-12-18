# Local validation receipt — 2026-12-17 America/Toronto

- Completed (UTC): 2026-12-18T03:02:47Z
- Fixed command: `./scripts/validate.sh`
- Result: PASS
- Rust: 1,876 handwritten functional lines
- TypeScript: 336 presentation/test lines
- Handwritten runtime JavaScript: 0 files
- Rust workspace: 23 production crates plus one isolated benchmark crate
- Domain model: 10 bounded contexts
- Decisions: 25 accepted ADRs
- Rust tests: 39 passed
- Frontend unit tests: 2 passed
- Browser: 16 Playwright journeys across desktop and mobile passed
- Production npm audit: 0 vulnerabilities
- RustSec: 0 advisories
- Unsafe scan: 0 first-party unsafe blocks
- Benchmark: 83.33% baseline recall, 100% candidate recall, 100% precision, +16.67 points, zero serialized raw leaks
- Visual inspection: regenerated desktop and mobile success-state screenshots inspected at native dimensions
- Publication boundary: hosted CI records the exact default-branch SHA and uploads the SHA-keyed clean-state receipt.

Development-only npm tooling reports six advisories; none are present in the production dependency graph (`npm audit --omit=dev`).
