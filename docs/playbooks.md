# Fjell http-api for Rust playbooks

## Change the component

1. Round-trip /accounts/acct-7/statements/2026-11/entries/0 and inspect parent order.
2. Reject empty IDs, path separators, encoded separators, fractional IDs and noncanonical integers.
3. Give a numeric route the string ID "0". Check rejection before starting a request.
4. Keep private responses out of shared caches. Verify headers on a host response as well
   as the value returned by this component.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
