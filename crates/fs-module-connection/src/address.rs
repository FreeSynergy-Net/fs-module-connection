//! The judge of a resolved address.
//!
//! Pattern: Strategy (one rule over the two address families, the answer is a plain yes or the closed reason) - the door judges the
//! RESOLVED address, never the text of the host. Everything that is not a public global address is refused: loopback, private,
//! shared (carrier-grade NAT), link-local (which holds the cloud metadata address), unique-local, multicast, documentation,
//! benchmarking, reserved, broadcast, the unspecified address, and every address that embeds another one (IPv4-mapped IPv6, NAT64,
//! 6to4, Teredo), because the embedded address would have to be judged too and a stricter answer is always allowed.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use super::Reason;

/// Whether `address` may be connected to.
///
/// # Errors
/// `Reason::Private` for every address outside the public global ranges.
pub fn judge(address: IpAddr) -> Result<(), Reason> {
    let public = match address {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => public_v6(v6),
    };
    if public { Ok(()) } else { Err(Reason::Private) }
}

fn public_v4(address: Ipv4Addr) -> bool {
    let [a, b, c, _] = address.octets();
    let refused = a == 0 // this network and the unspecified address
        || a == 10 // private
        || (a == 100 && (64..=127).contains(&b)) // shared address space (carrier-grade NAT)
        || a == 127 // loopback
        || (a == 169 && b == 254) // link-local, with the cloud metadata address 169.254.169.254
        || (a == 172 && (16..=31).contains(&b)) // private
        || (a == 192 && b == 0 && c == 0) // IETF protocol assignments
        || (a == 192 && b == 0 && c == 2) // documentation
        || (a == 192 && b == 88 && c == 99) // 6to4 relay anycast
        || (a == 192 && b == 168) // private
        || (a == 198 && (18..=19).contains(&b)) // benchmarking
        || (a == 198 && b == 51 && c == 100) // documentation
        || (a == 203 && b == 0 && c == 113) // documentation
        || a >= 224; // multicast, reserved and the broadcast address
    !refused
}

fn public_v6(address: Ipv6Addr) -> bool {
    let s = address.segments();
    // Only the global unicast block 2000::/3 can be public; everything else (::/8 with the unspecified, loopback and mapped
    // addresses, fc00::/7 unique-local, fe80::/10 link-local, ff00::/8 multicast, NAT64 64:ff9b::/96) is refused by that one line.
    if s[0] & 0xe000 != 0x2000 {
        return false;
    }
    let refused = s[0] == 0x2001 && (s[1] < 0x0200 // 2001::/23: the IETF protocol blocks (Teredo, benchmarking, ORCHID, ...) are not global
            || s[1] == 0x0db8) // documentation
        || s[0] == 0x2002 // 6to4 embeds an IPv4 address
        || (s[0] == 0x3fff && s[1] <= 0x0fff); // documentation 3fff::/20
    !refused
}
