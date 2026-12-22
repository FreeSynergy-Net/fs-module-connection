//! `fs-module-connection`: the native module that holds our accounts at outside services and is the one door every call to the
//! outside goes through (account records, the holder's consent, limits, the egress checks). No code yet: see `CHECKLIST.md`.
//!
//! Pattern: Ports and Adapters - the kernel owns the connection port (`fs-kernel-connection`); this module is the one server that
//! answers it. Not published (`publish = false`) until it has code of its own.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
