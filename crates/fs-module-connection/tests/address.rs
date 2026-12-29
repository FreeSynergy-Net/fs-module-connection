//! Kit rows of the address judge: every refused range with its first and last address, and the public addresses next to each edge
//! (an edge off by one is a mutant these rows kill).
//!
//! Pattern: Table-driven test - one row per address, the answer is the closed reason or a plain yes.

use std::net::IpAddr;

use fs_module_connection::{Reason, judge};

fn refused(text: &str) {
    let address: IpAddr = text.parse().expect("a test address");
    assert_eq!(
        judge(address),
        Err(Reason::Private),
        "{text} must be refused"
    );
}

fn public(text: &str) {
    let address: IpAddr = text.parse().expect("a test address");
    assert_eq!(judge(address), Ok(()), "{text} must be allowed");
}

#[test]
fn refuses_this_network_loopback_and_private_ranges() {
    for text in [
        "0.0.0.0",
        "0.255.255.255",
        "10.0.0.0",
        "10.255.255.255",
        "127.0.0.1",
        "127.255.255.255",
        "172.16.0.0",
        "172.31.255.255",
        "192.168.0.0",
        "192.168.255.255",
    ] {
        refused(text);
    }
    for text in [
        "1.0.0.0",
        "9.255.255.255",
        "11.0.0.0",
        "126.255.255.255",
        "128.0.0.0",
        "172.15.255.255",
        "172.32.0.0",
        "192.167.255.255",
        "192.169.0.0",
    ] {
        public(text);
    }
}

#[test]
fn refuses_shared_link_local_and_the_metadata_address() {
    for text in [
        "100.64.0.0",
        "100.127.255.255",
        "169.254.0.0",
        "169.254.169.254",
        "169.254.255.255",
    ] {
        refused(text);
    }
    for text in [
        "100.63.255.255",
        "100.128.0.0",
        "169.253.255.255",
        "169.255.0.0",
    ] {
        public(text);
    }
}

#[test]
fn refuses_documentation_benchmarking_and_special_blocks() {
    for text in [
        "192.0.0.0",
        "192.0.0.255",
        "192.0.2.0",
        "192.0.2.255",
        "192.88.99.0",
        "192.88.99.255",
        "198.18.0.0",
        "198.19.255.255",
        "198.51.100.0",
        "198.51.100.255",
        "203.0.113.0",
        "203.0.113.255",
    ] {
        refused(text);
    }
    for text in [
        "192.0.1.0",
        "192.0.3.0",
        "192.88.98.255",
        "192.88.100.0",
        "198.17.255.255",
        "198.20.0.0",
        "198.51.99.255",
        "198.51.101.0",
        "203.0.112.255",
        "203.0.114.0",
    ] {
        public(text);
    }
}

#[test]
fn refuses_multicast_reserved_and_broadcast() {
    for text in [
        "224.0.0.0",
        "239.255.255.255",
        "240.0.0.0",
        "255.255.255.254",
        "255.255.255.255",
    ] {
        refused(text);
    }
    public("223.255.255.255");
}

#[test]
fn allows_public_ipv4() {
    for text in ["8.8.8.8", "1.1.1.1", "93.184.216.34", "185.199.108.153"] {
        public(text);
    }
}

#[test]
fn refuses_ipv6_that_is_not_global_unicast() {
    for text in [
        "::",
        "::1",
        "::ffff:127.0.0.1",
        "::ffff:8.8.8.8",
        "::127.0.0.1",
        "fd00:ec2::254",
        "fc00::1",
        "fdff::1",
        "fe80::1",
        "febf::1",
        "ff02::1",
        "64:ff9b::7f00:1",
        "100::1",
    ] {
        refused(text);
    }
}

#[test]
fn refuses_ipv6_documentation_the_iana_blocks_and_6to4() {
    for text in [
        "2001:db8::1",
        "2001:db8:ffff::1",
        "2001::1",
        "2001:0:ffff::1",
        "2001:2::1",
        "2001:10::1",
        "2001:1::1",
        "2001:3::1",
        "2001:1ff:ffff::1",
        "2002::1",
        "2002:7f00:1::1",
        "3fff::1",
        "3fff:fff::1",
    ] {
        refused(text);
    }
    for text in [
        "2001:200::1",
        "2001:201::1",
        "2001:db7::1",
        "2001:db9::1",
        "3fff:1000::1",
        "2003::1",
    ] {
        public(text);
    }
}

#[test]
fn allows_public_ipv6() {
    for text in [
        "2606:4700:4700::1111",
        "2a00:1450:4001::200e",
        "2001:4860:4860::8888",
    ] {
        public(text);
    }
}
