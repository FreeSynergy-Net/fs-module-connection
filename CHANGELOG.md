# Changelog

Version = tag.

## Unreleased

- The registry of our crates is read from the sparse index of the Repository: the address in `.cargo/config.toml` is switched with the tool (`fs-ci pin-deps --registry`; the lock holds no registry source of ours, so it is untouched) and the check and windows callers name a tool revision that allows the sparse index; no package or version changes. (AI-assisted by Claude Sonnet 5.5)

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the empty module repo with its CI callers and a workspace; the sheet follows.
- The egress core, offline and without a network client: the judge of a resolved address (every non-public range, also the cloud metadata address and every address that embeds another one), the resolver port with the whole-answer rule (one refused address refuses the request, an empty answer is `Unresolved`) and the redirect rule (same scheme, host and port only, ceiling 3, never raised by data). Closed refusal codes `url.private`, `url.resolve`, `url.redirect`.
- The judge refuses the whole 2001::/23 block (the IETF protocol blocks), not only Teredo and benchmarking.
- The account sheet: `commands.toml` with the kind `account` (extends `Object`; holder (a Person, read only), service, endpoint, way, credential reference, platform owner, read-only status), owner-only rights, create, update and delete only by a human, the generated `catalog/commands.json` and the texts of its labels.
- The limiter: one token bucket per account and endpoint class with the clock handed in, `NotYet { until }` instead of an error, a penalty from the service that blocks the key until its time, an unknown class refused, and a settings profile that can only tighten a limit sheet and cannot add a class.
