# VaultGhost v0.2 – Public Red‑Team Review Checklist

We invite adversarial review of the protocol design and reference stub. Focus areas:

## A. Coercion Resistance

- [ ] **Rubber‑hose**: Can an attacker with physical access force disclosure of a CoercionLock? Does the time‑lock hold under coercion?
- [ ] **Lawful compulsion**: How do different jurisdictions treat compelled decryption? Does the watchtower model survive legal pressure?
- [ ] **Time‑lock bypass**: Are there side‑channel attacks (e.g., power analysis) to infer key material before unlock time?
- [ ] **Dead‑man switch**: Can an adversary simulate the “dead” condition (e.g., preventing check‑in) to force premature unlock?

## B. Root‑Anchor Decentralization

- [ ] **Consortium composition**: The stub defines a “measurable decentralization metric ≥7 independent jurisdictions.” What is the actual metric? Provide test vectors.
- [ ] **Collusion scenarios**: If 4 out of 7 anchors collude, what damage is possible? Specify attack surface.
- [ ] **Beacon integrity**: How is the consortium root anchored to a public ledger? Is it replay‑attestable?
- [ ] **User self‑host**: What are the failure modes of user‑hosted anchors (e.g., offline, key loss)? How does the protocol handle them?

## C. Metadata Leakage

- [ ] **Timing patterns**: The stub includes padding hooks. Can a passive observer infer session type (e.g., therapy vs. finance) from message length distributions despite padding?
- [ ] **Token‑length correlation**: With differential privacy noise added, does the noise distribution accidentally reveal the original distribution?
- [ ] **Network metadata**: Even with encrypted content, can interaction graphs (who talks to which provider) be deanonymized?

## D. Provable Output Correspondence

- [ ] **Merkle leaf verification**: The stub uses a simple hash of the session record. Does this guarantee that the provider actually generated the response? (Hint: No – need model‑specific binding.)
- [ ] **Cross‑provider replay**: The stub does not yet define canonical serialization. Provide test vectors that break replay between different providers.

## E. Formal Verification

- [ ] **Security properties**: Unforgeability, non‑repudiation, selective disclosure – can any property be proven false with the current stub?
- [ ] **Key recovery**: The social recovery mechanism uses Shamir + ZK threshold. Is the ZK construction sound given the stubbed primitives?

**Submission instructions**: Open a GitHub issue with the tag `red‑team`. Bounties will be awarded for novel breaks that invalidate core security goals.

*This checklist is a living document; we will update based on community input.*
