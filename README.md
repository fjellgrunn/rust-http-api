# fjell-http-api · Rust

Declare route segment types, parse a root-first path into an Item key and construct a response. Supply the network transport separately.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-http-api/tree/498540b438e82639729866843aef83e8643cbca2) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Map a URL to a key

A route lists the outermost parent first. A Fjell location list puts the nearest parent first. Parse each segment with its declared ID type. A string with the characters `0` and a numeric zero need different handling.

**Public API** · `IdType`, `Segment`, `Route`, `Response`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-http-api = { git = "https://github.com/fjellgrunn/rust-http-api", rev = "498540b438e82639729866843aef83e8643cbca2" }
```

[API reference](https://getfjell.com/http-api.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-http-api) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-http-api)

## Implementation details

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
- Related libraries · [types](https://github.com/fjellgrunn/rust-types)
- The [component guide](https://getfjell.com/http-api.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-http-api)
