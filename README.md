# Explain dependency paths and build order

Compute a deterministic dependency-first order for packages reachable from a root. If a reachable cycle blocks that order, list the blocked packages. The `why` command prints one shortest dependency path.

## Input

Provide `package NAME` for a standalone package or `depends PARENT CHILD` for an edge. A repeated edge is treated as one dependency.

## Run

```sh
cargo run --locked -- why server clock < examples/dependencies.txt
```

Expected stdout:

```text
server -> logging -> clock
```

Use `plan server` to list a build order. Exit 1 indicates a cycle or unreachable target. Invalid records or arguments exit 2.

Run the Rust tests with `cargo test --locked`.

## Future work

Inputs are explicit dependency graphs. Atto package extraction, unused dependency detection and effect propagation are future work.

This project covers the scope proposed under `atto-dependency.rs`.

## Input limits

Standard input is limited to 1 MiB.
