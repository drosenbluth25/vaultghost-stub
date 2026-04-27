# Contributing

Thank you for your interest in this repository. It is an experimental reference stub for the VaultGhost design concept. Contributions that help clarify the design, improve documentation accuracy, or surface adversarial review of the ideas are welcome.

## Before you contribute

- This repository is a stub. The code is illustrative and not production-ready. Contributions should preserve that framing rather than make the stub appear to provide guarantees it does not.
- The repository's licensing is pending. Until a `LICENSE` file is added, no open-source license should be assumed. By opening an issue or pull request you agree that the maintainer may incorporate, modify, or decline your contribution at their discretion, and that licensing terms for the repository may be set later.
- Contributions are expected to be your own original work. Do not submit material you are not entitled to contribute.

## How to contribute

### Issues

Open a GitHub issue for:

- Design questions or critiques against the stub's structure.
- Documentation that is unclear, misleading, or overstates guarantees.
- Bugs in the stub code that misrepresent the design.
- Adversarial review notes — please use the existing red-team framing in `CHECKLIST.md` where it fits.

For suspected security issues, see `SECURITY.md`.

### Pull requests

Pull requests should be small, focused, and easy to review:

- One concern per pull request.
- Describe the change, the motivation, and any trade-offs in the PR description.
- Update relevant documentation (`README.md`, `CHECKLIST.md`) when behavior or framing changes.
- Do not introduce dependencies casually. The Python stub uses the standard library only; please keep it that way unless the PR specifically argues for a dependency and the maintainer agrees.
- Do not make claims about third-party model providers, their internals, hidden state, or undisclosed system prompts. The repository's evidence boundary is documented in `README.md`; please respect it.

### Style

- Match the style of the existing code. Keep the stub small and readable.
- Comments should explain why something is the way it is, not restate what the code already says.
- Avoid adding speculative protocol expansion. If you want to propose a larger design change, open an issue first to discuss scope before writing code.

## Review

The maintainer reviews contributions on a best-effort basis. There is no committed response time. Pull requests may be accepted, rejected, or left open pending broader design decisions. Acceptance does not imply endorsement of any wider claim than what the code itself demonstrates.

## Code of conduct

Be respectful. Critique designs, not people. Adversarial technical review is encouraged; personal attacks are not.
