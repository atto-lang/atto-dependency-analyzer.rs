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

## Repository-specific AI execution handoff (proposed)

### Scope and ownership

Deterministic dependency graph and explanation tooling; not the build executor. Existing `src/main.rs` computes reachable dependency-first order and shortest explanation paths.

### Architecture and integration

Proposed modules: graph.rs, plan.rs, witness.rs, invalidation.rs, manifest.rs; tests/fixtures/. Coordinate with atto-index.rs, atto-package.rs, atto-cache.rs and atto-integration.rs. Proposed paths are not assertions about the current tree. Inspect existing source and reuse existing code before introducing new modules.

### Phased delivery

- [ ] Preserve current parser and CLI exit statuses.
- [ ] Add stable versioned package and edge identities.
- [ ] Separate cycle members from transitively blocked packages using SCCs.
- [ ] Add reverse invalidation and digest-pinned build inputs.
- [ ] Compare incremental plans with clean builds.

### Acceptance and verification

Enumerate small graphs and validate order against independent permutation oracle; verify cycle witnesses and unreachable cycles, duplicate edges and deterministic ties. Distinguish dependency graph completeness from actual artifact qualification.

Run applicable locked Rust tests, formatting and strict lint checks; record actual commands, toolchain, exact head/tree, test counts, negative controls and results. Record compiler parity separately for Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime when applicable. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance). Host tests, bounded models, solver proofs and compiled guest tests are different evidence classes. UNKNOWN and zero-step CI are not PASS.

### AI agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions; inspect current main and competing/legacy PRs. Stack dependent work, resolve conflicts semantically, and requalify changed trees. Use scoped draft PRs with evidence and explicit blockers. Alternate private CI requires independently authorized exact source/destination transfer and verified tree identity, never cross-org credentials. Do not bypass review or branch protections. Update this plan with exact evidence and next smallest independently testable slice.
