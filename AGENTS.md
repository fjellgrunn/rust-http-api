# Using fjell-http-api 0.1.0-alpha.1 with an agent

The wire format has to recover a typed address and distinguish absence from a failed request. Define both before generating a client.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `IdType`, `Segment`, `Route`, `Response`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Set an IdType on each segment and build the route from root to leaf. Exercise path and parse in both directions. Reject a noncanonical encoding before choosing a storage record.

**Skip it when appropriate.** A single in-process function has no HTTP status or path convention to reconcile.

**First test.** Return a server failure or interrupt the request. The client must not cache a missing entry or treat this as an empty success.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell http-api for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Use one ID representation per segment. Keep transport and authorization in the host.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
