# fs-module-connection checklist

What is left to complete this repo (English; public, no internal notes).

- [x] first landing: the docs-only first head is reviewed and landed (main exists since 28.12.; no tag)
- [ ] CN-0 stock: crates and platform facts for the first kinds (mail, Matrix, a git host), official pages only
- [ ] extend the base crate `fs-kernel-connection` (already released, with `AddressRule`, `Fetch`, `LeaseRef`, `ByteCap`, `TimeCap`): `ServiceConnection`, `ServiceAccount`, the `Limiter` port; the old address rule in the events crate is deleted with no re-export
- [ ] the account sheet is written (`commands.toml`, kind `accounts`, owner-only, create/update/delete human-only, read-only status; the catalog is generated): the rules that need code stay open: a credential is only a vault reference name (never a secret), the way `public` carries no credential, the endpoint is parsed by the contract's `ServiceEndpoint` on every write, `holder` cannot change after create, and the status is written only by the module's own checks and penalties (rows with a mutant each)
- [ ] the egress door, the client head: one function for every outbound request that takes a checked endpoint, hands the door's own resolver (`resolve_checked`) to the client so it connects only to the returned addresses, re-resolves and judges every redirect hop (`RedirectPolicy`), keeps proxies off, TLS always on (SNI = the account host), no pool shared between leased accounts, and bounds every answer in bytes and time before parsing (the judge, the resolver rule and the redirect rule are in the crate already)
- [ ] egress floors, the rest as kit rows with a mutant run: oversize and slow answers, a redirect that carries no lease, no pool shared between accounts (the rows of the judge, the whole-answer rule, rebinding and the redirect rule are in `tests/`)
- [ ] canary row: the lease never appears in a log line, an error text or Debug output
- [ ] human-only actions at the door: link a session, add a credential, switch a way, register a LOCAL service (pinned to one exact host:port, never the metadata or a link-local address)
- [ ] one process per account for every leased way (never the person's OS user); a shared process only for the `public` way
- [ ] limiter per (account, endpoint class): the `Limiter` port of the base crate `fs-kernel-connection` (the card above), implemented inside this module (no new library crate); a settings profile may only make a limit stricter
- [ ] full test and Opus review before V1 (security module)
- [ ] client head rows: the client connects only to the list `resolve_checked` returned, re-resolves and judges EVERY allowed redirect hop (a name can rebind between two hops), and sets SNI to the origin host
- [ ] hosts are stored as punycode (ASCII) before `Origin::new`; the endpoint of the contract already refuses anything else
