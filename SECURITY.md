# Security Policy

## Status of this repository

This repository is an experimental reference stub. It is not a production system, and the code here is not cryptographically sound. Do not deploy it, integrate it into a security-sensitive system, or rely on its outputs for any property of trust, integrity, or non-repudiation.

## Scope

Security reports about this repository are welcome. In-scope topics include:

- Design flaws or unstated assumptions in the stub data structures and protocol sketch.
- Mismatches between documentation claims and actual behavior of the stub code.
- Bugs in the stub Python or Rust code that could mislead a reader about the design's intent.
- Documentation that overstates the guarantees this stub provides.

Out of scope:

- Vulnerabilities derived from running this stub in production. The stub is not intended for production use; please do not test it against live systems.
- Issues in third-party services, dependencies, or hosting infrastructure not contained in this repository.
- Claims about systems, deployments, or providers outside this repository.

## Reporting

Please report suspected issues by opening a GitHub issue with the label `security` on this repository. If you believe a report should not be public before triage, indicate that in the issue and request a private channel before sharing details.

When reporting, please include:

- A clear description of the issue and where in the repository it appears.
- Steps to reproduce or a pointer to the relevant lines.
- Your assessment of impact, scoped to this stub.

## What to expect

Because this is an experimental stub maintained on a best-effort basis, there is no committed response time or fix SLA. Reports will be acknowledged when the maintainer is able to review them. Fixes may take the form of code changes, documentation changes, or a decision to leave the stub as-is with a noted limitation.

## What this policy does not promise

This policy does not assert any legal conclusion, regulatory status, or compliance claim. It does not commit the maintainer to any particular cryptographic property, threat model, or guarantee beyond what is explicitly demonstrated by the code in the repository at a given commit.
