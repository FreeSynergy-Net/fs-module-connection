# fs-module-connection checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch `unreviewed/first-landing` is reviewed and landed
- [ ] CN-0 stock: crates and platform facts for the first kinds (mail, Matrix, a git host), official pages only
- [ ] base crate `fs-kernel-connection` in the kernel (`ServiceConnection`, `ServiceAccount`, `AddressRule` moved from the events crate with no re-export, `Limiter` port): this repo waits for it
- [ ] the account record as a sheet kind (holder, way, lease reference, status), with the owner-only rights rule
- [ ] the egress door: one function for every outbound request (scheme allow-list, no userinfo, resolve once and connect to the checked address, every redirect checked again)
- [ ] egress floors as kit rows with a mutant each: private range, IPv4-mapped IPv6, metadata address, rebinding (fake resolver), redirect to a private address or another scheme, oversize and slow answers
- [ ] canary row: the lease never appears in a log line, an error text or Debug output
- [ ] human-only actions at the door: link a session, add a credential, switch a way, register a LOCAL service
- [ ] one process per account for every leased way (never the person's OS user); a shared process only for the `public` way
- [ ] limiter per (account, endpoint class) over `fs-lib-limiter`; a settings profile may only make a limit stricter
- [ ] full test and Opus review before V1 (security module)
