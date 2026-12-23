# Fjell http-api for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

Typed root-first Fjell routes and private JSON response metadata.

A route maps fixed collection names and ID types onto a full primary or contained key.
A URL lists the outermost parent first. The portable location array goes the other way.
Route segments use ASCII letters, digits, hyphens and underscores. Integers have a single
canonical spelling. This layer is independent of any HTTP server and never opens a socket.

## Try this checkout

```sh
cargo test --locked --all-features
```

```rust
use fjell_http_api::{Route, Segment, IdType};

fn main() -> fjell_types::Result<()> {
    let route = Route::new(vec![
        Segment::new("albums", "album", IdType::Text)?,
        Segment::new("tracks", "track", IdType::Number)?,
    ])?;
    let key = route.parse("/albums/A/tracks/3")?;
    assert_eq!(route.path(&key)?, "/albums/A/tracks/3");
    Ok(())
}
```

## Component boundary

- Cargo crate `fjell-http-api` exposes `fjell_http_api`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types)
- The [component guide](https://getfjell.com/http-api.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-http-api)
