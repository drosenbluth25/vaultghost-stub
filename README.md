# VaultGhost v0.2 – Reference Implementation Stub

## Purpose

VaultGhost is an exploratory design for a verifiable, tamper-evident record of human–AI interactions. This repository hosts a minimal reference stub intended for inspection, discussion, and adversarial review of the design ideas — not for use as a production system.

## Status

**Experimental / pre-alpha stub.** This repository contains placeholder code and design notes only. Cryptographic primitives, serialization formats, signing, anchoring, and verification logic in this stub are illustrative and are not cryptographically sound. Treat everything here as a conversation starter, not as a working security product.

## What This Repository Contains

```
vaultghost-stub/
├── README.md
├── CHECKLIST.md          # Red-team review checklist (design questions)
├── rust/
│   ├── Cargo.toml
│   └── src/lib.rs        # Stub data structures
└── python/
    ├── vaultghost_stub.py  # Stub data structures and helpers
    └── cli.py              # Minimal CLI for record/verify demos
```

The Python module defines stub `SessionRecord`, key generation, signing, and anchor helpers. The Rust crate currently contains stub type definitions only. Neither side is wire-compatible with the other; they exist to sketch the shape of a record, nothing more.

## Verification / Usage

The commands below are the only operations this stub actually supports. They are demonstrations of the data shape; they do not produce a meaningful security guarantee.

### Python

```bash
cd python
python cli.py record --prompt "Hello" --response "World"
python cli.py verify --record '<JSON string or path to JSON file>'
```

`record` prints a JSON `SessionRecord` with a stub signature. `verify` performs a placeholder check that a signature field is non-empty — it does not verify any cryptographic property.

### Rust

```bash
cd rust
cargo build
```

The Rust side currently builds the stub library only. There are no example binaries yet.

## Relationship to VaultGhost

This repository is a public reference stub for the VaultGhost design concept. It is not the VaultGhost system. Any properties described in design documents — anchoring, coercion resistance, decentralization, formal guarantees — are aspirational targets for the design, not properties of the code in this repository. Do not infer the existence, deployment, or operational state of any broader VaultGhost system from the contents of this stub.

## Evidence Boundary

VaultGhost verifies records within a captured boundary. It can verify hashes, signatures, schemas, timestamps, declared metadata, and replayable artifacts. It does not claim visibility into hidden model weights, provider-side logs, undisclosed system prompts, or private infrastructure.

## License

License decision pending. No open-source license should be assumed until a LICENSE file is added.

Earlier drafts of this README mentioned CC0 1.0. That language is pending owner confirmation and should not be treated as an active license claim until a LICENSE file is committed to the repository.
