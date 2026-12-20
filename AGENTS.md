# Unicron Project

## Purpose

Unicron is a Rust-based, cross-platform inference infrastructure and systems-operations platform. It manages heterogeneous devices and inference servers, exposes stable model-inference endpoints, collects hardware and network-health data, and executes controlled operational actions.

## Scope

- Discover and register participating devices
- Maintain device state, availability, and telemetry
- Coordinate between a central coordinator and per-device daemons
- Provide a CLI for explicit operations
- Start, stop, inspect, and select inference services
- Expose Unicron-owned inference endpoints that hide backend/machine differences
- Route inference and allocate resources across suitable hardware
- Collect hardware statistics and deterministic network diagnostics
- Provide a cross-system view of inference servers, node health, and resource use
- Support Orion and other clients without depending on a single agent harness or model

## Engineering Principle

> Probabilistic where necessary, deterministic wherever possible.

Operational behavior should be implemented explicitly in Rust where reliable rules can be expressed. Language models should have bounded, validated roles rather than unrestricted OS control.

## Project Structure

```
unicron/
├── Cargo.toml              # Workspace root manifest
├── Cargo.lock               # Dependency lockfile
├── target/                  # Build artifacts (debug, incremental)
├── crates/
│   ├── unicorn-coordinator/  # Central coordinator service
│   ├── unicorn-daemon/       # Per-device daemon
│   └── unicorn-protocol/     # Shared protocol types (HADES)
└── AGENTS.md                 # This file
```

## Current State

- **Status:** Active
- **Created:** 2026-12-19
- **Last updated:** 2026-12-19
- **Language:** Rust
- **Platforms:** Cross-platform (Windows, macOS, Linux)

### Known Checkpoints

**Demonstrated:**
- Rust/Cargo workspace on HADES at `/home/sirnoogets/unicron`
- `unicron-coordinator` and `unicron-protocol` confirmed as workspace components
- Daemon connected locally to the coordinator over standard-library TCP
- Daemon sent HADES device information as Serde JSON
- Coordinator deserialized it into `unicron_protocol::Device` and printed fields
- Step 23 completed successfully

**Instructed but not yet verified:**
- Step 24: Sender changed to NDJSON using `writeln!`
- Step 25: Receiver changed to `BufReader`, `read_line`, and `serde_json::from_str`

**Not implemented at demonstrated checkpoint:**
- Stored device registry
- Proven remote, cross-machine participation
- Persistent state, heartbeats, telemetry, or command dispatch
- Unicron-owned inference endpoints or routing
- Cross-platform hardware and network diagnostics
- Orion integration
- Embedded natural-language translation

## Immediate Resume Point

1. Locate and inspect the actual HADES repository and Cargo workspace
2. Verify whether the Step 24 NDJSON sender edit exists
3. Verify whether the Step 25 buffered reader and `from_str` edit exists
4. Run the coordinator and actual daemon package end-to-end
5. Record the result
6. Only after success, begin the smallest useful in-memory device registry

## Known Commands

```bash
cargo run -p unicron-coordinator
```

Read the daemon package name from its manifest rather than guessing.

## Project Notes

- [[01 Architecture and Runtime]]
- [[02 Development Log]]
- [[03 Decisions and Open Questions]]
- [[04 Source Conversation Notes]]
- [[05 OpenClaw Handoff - 2026-12-19]]
- [[06 Current Checkpoint and Roadmap]]
- [[07 Learning Approach]]
- [[08 Long-Term Vision and Target Architecture]]
- [[Unicron Long-Term Vision and Target Architecture.pdf|Long-Term Vision and Target Architecture PDF]]

## Next Steps

- Verify the Step 24/25 protocol changes in the daemon code
- Run end-to-end coordinator + daemon test
- Begin implementing an in-memory device registry
- Build out the cross-system view of inference servers
