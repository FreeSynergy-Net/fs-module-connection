# fs-module-connection checklist

What is left to complete this repo (English; public, no internal notes).

- [x] first landing: the docs-only first head is reviewed and landed (main exists since 28.12.; no tag)
- [ ] CN-0 stock: crates and platform facts for the first kinds (mail, Matrix, a git host), official pages only
- [ ] extend the base crate `fs-kernel-connection` (already released, with `AddressRule`, `Fetch`, `LeaseRef`, `ByteCap`, `TimeCap`): `ServiceConnection`, `ServiceAccount`, the `Limiter` port; the old address rule in the events crate is deleted with no re-export
- [ ] the account sheet is written (`commands.toml`, kind `account`, owner-only, update/delete human-only, read-only status and holder; the catalog is generated). Because the holder is read only (a Person, so a generic update cannot move an account and its credential to someone else), CREATING an account needs the module's own native word that sets the holder to the caller: write it. Rules that need code stay open, each with rows and a mutant: a credential is only a vault reference name and the way `public` carries no credential; the endpoint is parsed by the contract's `ServiceEndpoint` on every write; the status is written only by the module's own checks and penalties; the vault resolves a credential name only for the holder; the endpoint floor refuses private and loopback targets unless the way allows them (a local service is registered by a human)
- [ ] the egress door, the client head: one function for every outbound request that takes a checked endpoint, hands the door's own resolver (`resolve_checked`) to the client so it connects only to the returned addresses, re-resolves and judges every redirect hop (`RedirectPolicy`), keeps proxies off, TLS always on (SNI = the account host), no pool shared between leased accounts, and bounds every answer in bytes and time before parsing (the judge, the resolver rule and the redirect rule are in the crate already)
- [ ] egress floors, the rest as kit rows with a mutant run: oversize and slow answers, a redirect that carries no lease, no pool shared between accounts (the rows of the judge, the whole-answer rule, rebinding and the redirect rule are in `tests/`)
- [ ] canary row: the lease never appears in a log line, an error text or Debug output
- [ ] human-only actions at the door: link a session, add a credential, switch a way, register a LOCAL service (pinned to one exact host:port, never the metadata or a link-local address)
- [ ] one process per account for every leased way (never the person's OS user); a shared process only for the `public` way
- [ ] limiter per (account, endpoint class): the `Limiter` port of the base crate `fs-kernel-connection` (the card above), implemented inside this module (no new library crate); a settings profile may only make a limit stricter
- [ ] full test and Opus review before V1 (security module)
- [ ] client head rows: the client connects only to the list `resolve_checked` returned, re-resolves and judges EVERY allowed redirect hop (a name can rebind between two hops), and sets SNI to the origin host
- [ ] hosts are stored as punycode (ASCII) before `Origin::new`; the endpoint of the contract already refuses anything else
- [ ] the status of a new account: it is required and read only, so the native create word writes `unlinked`, with a row
- [ ] `way` becomes a closed choice of the ways the kinds serve (`public` = no credential) once the served ways are known; until then it is a free key that no code acts on before the contract check
- [ ] the kind `account` gets `word_written = ["holder", "status", "penalisedUntil"]` in the SAME head as the native create word (holder = the caller, never an argument; the status written `unlinked`) and once `fs-blueprint commands` knows the attribute (today it answers `unknown field word_written`); until then the generic create is not offered (`words` has no `create`) and nothing writes the three read-only fields
- [ ] swap the git revision dependency on `fs-connection-contract` for the registry version until the contract is in the index
- [ ] the `Transport` adapter of the client head: connects only to the judged list, opens the lease for this exchange only and sends it to the account's host only, keeps proxies off, TLS on with SNI = the origin host, bounds the reply in bytes and time
- [ ] the head of the native create word carries a row proving that a GENERIC create is refused (the records set still names `create`, and the holder is required and read only)
- [ ] the `Transport` adapter states the method and body rule of a redirect: a body only on 307 and 308; on 301, 302 and 303 the request goes on without a body or is refused; a row in the adapter (the door resends what it was given on every hop today)
