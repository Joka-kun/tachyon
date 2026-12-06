//! DNS wire-format query construction and FakeIP response parsing.
//!
//! This module is shared by diagnostics and CoreManager; it has no dependency on either.

fn skip_dns_name(buf: &[u8], mut pos: usize) -> Option<usize> {
    for _ in 0..128 {
        let &len = buf.get(pos)?;
        if len == 0 {
            return Some(pos + 1);
        }
        if (len & 0xC0) == 0xC0 {
            buf.get(pos + 1)?;
            return Some(pos + 2);
        }
        if (len & 0xC0) != 0 {
            return None;
        }
        pos = pos.checked_add(1 + (len as usize))?;
        if pos > buf.len() {
            return None;
        }
    }
    None
}

fn ipv4_in_cidr(ip: std::net::Ipv4Addr, cidr: &str) -> bool {
    let trimmed = cidr.trim();
    if let Some((ip_part, prefix_part)) = trimmed.split_once('/')
        && let (Ok(net), Ok(prefix)) = (
            ip_part.trim().parse::<std::net::Ipv4Addr>(),
            prefix_part.trim().parse::<u32>(),
        )
        && prefix <= 32
    {
        let mask = if prefix == 0 {
            0u32
        } else {
            u32::MAX << (32 - prefix)
        };
        return (u32::from(ip) & mask) == (u32::from(net) & mask);
    }
    let o = ip.octets();
    o[0] == 198 && (o[1] == 18 || o[1] == 19)
}

fn ipv6_in_cidr(ip: std::net::Ipv6Addr, cidr: &str) -> bool {
    if let Some((net, prefix)) = crate::store::parse_ipv6_cidr(cidr) {
        let mask = if prefix == 0 {
            0u128
        } else {
            u128::MAX << (128 - u32::from(prefix))
        };
        return (u128::from(ip) & mask) == (net & mask);
    }
    false
}

pub(crate) fn parse_dns_fakeip_response(
    buf: &[u8],
    expected_v4_cidr: &str,
    expected_v6_cidr: &str,
) -> (bool, String, u8) {
    if buf.len() < 12 {
        return (false, String::new(), 255);
    }
    let rcode = buf[3] & 0x0f;
    let qdcount = u16::from_be_bytes([buf[4], buf[5]]) as usize;
    let ancount = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    // Do not interpret unconsumed questions as answers when the work limit is hit.
    if ancount == 0 || qdcount > 32 {
        return (false, String::new(), rcode);
    }

    let mut pos = 12usize;
    for _ in 0..qdcount {
        let Some(next) = skip_dns_name(buf, pos) else {
            return (false, String::new(), rcode);
        };
        let Some(after_q) = next.checked_add(4) else {
            return (false, String::new(), rcode);
        };
        if after_q > buf.len() {
            return (false, String::new(), rcode);
        }
        pos = after_q;
    }

    for _ in 0..ancount.min(32) {
        let Some(after_name) = skip_dns_name(buf, pos) else {
            return (false, String::new(), rcode);
        };
        let Some(hdr_end) = after_name.checked_add(10) else {
            return (false, String::new(), rcode);
        };
        let Some(hdr) = buf.get(after_name..hdr_end) else {
            return (false, String::new(), rcode);
        };
        let rtype = u16::from_be_bytes([hdr[0], hdr[1]]);
        let rdlength = u16::from_be_bytes([hdr[8], hdr[9]]) as usize;
        let Some(rdata_end) = hdr_end.checked_add(rdlength) else {
            return (false, String::new(), rcode);
        };
        let Some(rdata) = buf.get(hdr_end..rdata_end) else {
            return (false, String::new(), rcode);
        };
        if rtype == 1 && rdata.len() == 4 {
            let ip = std::net::Ipv4Addr::new(rdata[0], rdata[1], rdata[2], rdata[3]);
            return (ipv4_in_cidr(ip, expected_v4_cidr), ip.to_string(), rcode);
        }
        if rtype == 28 && rdata.len() == 16 {
            let mut octets = [0u8; 16];
            octets.copy_from_slice(rdata);
            let ip = std::net::Ipv6Addr::from(octets);
            return (ipv6_in_cidr(ip, expected_v6_cidr), ip.to_string(), rcode);
        }
        pos = rdata_end;
    }

    (false, String::new(), rcode)
}

#[cfg(test)]
pub(crate) fn parse_dns_a_response(buf: &[u8]) -> (bool, String) {
    let (ok, ip, _) = parse_dns_fakeip_response(buf, "198.18.0.0/15", "fc00::/18");
    (ok, ip)
}

pub(crate) fn build_dns_query_packet(domain: &str, qtype: u16) -> Option<Vec<u8>> {
    let clean = domain.trim().trim_end_matches('.');
    if clean.is_empty() || clean.len() > 253 {
        return None;
    }
    let mut pkt = Vec::with_capacity(clean.len() + 18);
    pkt.extend_from_slice(&[
        0x54, 0x43, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]);
    for label in clean.split('.') {
        let bytes = label.as_bytes();
        if bytes.is_empty() || bytes.len() > 63 {
            return None;
        }
        pkt.push(bytes.len() as u8);
        pkt.extend_from_slice(bytes);
    }
    pkt.push(0x00);
    pkt.extend_from_slice(&qtype.to_be_bytes());
    pkt.extend_from_slice(&[0x00, 0x01]);
    Some(pkt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakeip_response_rejects_unconsumed_questions() {
        let mut packet = vec![0u8; 12];
        packet[2] = 0x80;
        packet[5] = 32;
        packet[7] = 1;
        for _ in 0..32 {
            packet.extend_from_slice(&[0, 0, 1, 0, 1]);
        }
        packet.extend_from_slice(&[0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 4, 198, 18, 0, 1]);

        assert_eq!(
            parse_dns_fakeip_response(&packet, "198.18.0.0/15", "fc00::/18"),
            (true, "198.18.0.1".to_string(), 0)
        );

        packet[5] = 33;
        assert_eq!(
            parse_dns_fakeip_response(&packet, "198.18.0.0/15", "fc00::/18"),
            (false, String::new(), 0)
        );
    }
}
