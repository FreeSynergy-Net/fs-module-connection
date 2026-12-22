# fs-module-connection

The module of FreeSynergy that holds our accounts at outside services (mail, Matrix, git hosts, feeds, weather sources and so on) and is the ONE door every call to the outside goes through. It keeps the account records, the holder's consent, the limits and the egress checks (scheme, address ranges, redirects, no credentials in an address). Secrets stay in the vault; a kind of service is a package behind the same base.

> **Status: an idea and a checklist, no code yet.** See [CHECKLIST.md](CHECKLIST.md).

Part of [FreeSynergy](https://github.com/FreeSynergy-Net). Licensed under either of MIT or Apache-2.0, at your option. Prepared with the help of an AI assistant (Claude).
