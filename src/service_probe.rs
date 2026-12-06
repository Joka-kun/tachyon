//! HTTPS service reachability probes shared by the control plane.
//!
//! A successful probe is HTTP reachability through the supplied transport,
//! not proof of account eligibility or of a particular leaf behind a group.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::process::Command;

pub(crate) fn sanitize_probe_host(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    for prefix in [
        "https://", "http://", "domain:", "full:", "keyword:", "geosite:", "regexp:",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
        }
    }
    s = s.split('/').next().unwrap_or("");
    if let Some((host_part, _port)) = s.split_once(':') {
        s = host_part;
    }
    s = s.trim_start_matches("*.").trim_matches('.');
    if s.is_empty()
        || s.len() > 253
        || s.starts_with('-')
        || s.ends_with('-')
        || !s.contains('.')
    {
        return None;
    }
    if !s
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
    {
        return None;
    }
    Some(s.to_ascii_lowercase())
}

fn parse_probe_time(value: Option<&str>) -> f64 {
    let Some(value) = value.map(str::trim) else {
        return 0.0;
    };
    if value.contains(',') {
        value.replace(',', ".").parse().unwrap_or(0.0)
    } else {
        value.parse().unwrap_or(0.0)
    }
}

fn service_http_outcome(http_code: u16, exit_code: i32) -> (bool, String) {
    if exit_code == 0 && (200..300).contains(&http_code) {
        return (true, format!("OK {http_code}"));
    }
    let reason = match exit_code {
        6 => "DNS Error",
        7 => "TCP Refused",
        28 => "Timeout",
        35 => "TLS Handshake Error",
        51 | 58 | 60 => "TLS Certificate Error",
        52 | 55 | 56 => "Conn Reset",
        0 if http_code != 0 => return (false, format!("HTTP {http_code}")),
        0 => "No HTTP response",
        _ => "HTTP probe failed",
    };
    (false, reason.to_string())
}

#[cfg(test)]
mod service_http_outcome_tests {
    use super::{parse_probe_time, service_http_outcome};

    #[test]
    fn probe_host_normalization_rejects_invalid_input() {
        for (input, expected) in [
            (" HTTPS://EXAMPLE.COM ", None),
            (" https://*.EXAMPLE.COM.:443/path ", Some("example.com")),
            ("domain:Example.COM", Some("example.com")),
            ("a-b.example", Some("a-b.example")),
            ("-a.example", None),
            ("a.example-", None),
            ("localhost", None),
            ("a_b.example", None),
            ("é.example", None),
            ("", None),
        ] {
            assert_eq!(super::sanitize_probe_host(input).as_deref(), expected);
        }
        let max_host = format!("{}.com", "a".repeat(249));
        assert_eq!(
            super::sanitize_probe_host(&max_host).as_deref(),
            Some(max_host.as_str())
        );
        assert!(super::sanitize_probe_host(&format!("a{max_host}")).is_none());
    }

    #[test]
    fn probe_time_accepts_decimal_formats_and_defaults() {
        for (input, expected) in [
            (Some(" 0.125 "), 0.125),
            (Some("0,125"), 0.125),
            (Some(""), 0.0),
            (Some("bad"), 0.0),
            (Some("1,2,3"), 0.0),
            (None, 0.0),
        ] {
            assert_eq!(parse_probe_time(input), expected);
        }
    }

    #[test]
    fn complete_successful_http_response_is_reachable() {
        for code in [200, 204, 206, 299] {
            assert_eq!(service_http_outcome(code, 0), (true, format!("OK {code}")));
        }
    }

    #[test]
    fn redirects_denials_rate_limits_and_server_errors_are_not_success() {
        for code in [0, 301, 302, 401, 403, 404, 429, 451, 500, 503] {
            assert!(!service_http_outcome(code, 0).0, "{code}");
        }
    }

    #[test]
    fn direct_probe_forces_direct_transport_and_secure_https() {
        let args = super::service_probe_curl_args("https://example.com/", None);
        assert_eq!(args.first().copied(), Some("-q"));
        assert!(!args.iter().any(|arg| *arg == "-k" || *arg == "--insecure"));
        let option = |name: &str| {
            let index = args
                .iter()
                .position(|arg| *arg == name)
                .expect("option exists");
            args.get(index + 1).copied().expect("option value exists")
        };
        assert_eq!(option("--proto"), "=https");
        assert_eq!(option("--proto-redir"), "=https");
        assert_eq!(option("--noproxy"), "*");
        assert!(!args.contains(&"-x"));
        assert_eq!(args.last().copied(), Some("https://example.com/"));
    }

    #[test]
    fn socks_probe_forces_the_selected_proxy_without_environment_bypass() {
        let proxy = "socks5h://127.0.0.1:1080";
        let args = super::service_probe_curl_args("https://example.com/", Some(proxy));
        let no_proxy = args
            .iter()
            .position(|arg| *arg == "--noproxy")
            .expect("noproxy exists");
        assert_eq!(args.get(no_proxy + 1).copied(), Some(""));
        let proxy_option = args
            .iter()
            .position(|arg| *arg == "-x")
            .expect("proxy exists");
        assert_eq!(args.get(proxy_option + 1).copied(), Some(proxy));
        assert_eq!(args.last().copied(), Some("https://example.com/"));
    }

    #[test]
    fn failed_curl_cannot_become_success_from_partial_http_status() {
        for code in [6, 7, 18, 28, 35, 51, 58, 60, 63] {
            assert!(!service_http_outcome(200, code).0, "{code}");
        }
    }
}

fn service_probe_curl_args<'a>(url: &'a str, socks_proxy: Option<&'a str>) -> Vec<&'a str> {
    let mut args = Vec::with_capacity(27);
    args.extend([
        "-q", // Ignore ~/.curlrc; diagnostic transport must be explicit.
        "-4",
        "-sS",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "-L",
        "--max-redirs",
        "2",
        "--connect-timeout",
        "6",
        "--max-time",
        "10",
        "-A",
        "Mozilla/5.0 (X11; Linux aarch64) TachyonProbe/2.0",
        "-r",
        "0-4095",
        "-o",
        "/dev/null",
        "-w",
        "%{http_code}|%{remote_ip}|%{time_namelookup}|%{time_connect}|%{time_appconnect}|%{time_starttransfer}",
    ]);

    // An empty --noproxy list forces the selected proxy for every host.
    // For a direct probe, "*" prevents inherited proxy environment variables.
    args.push("--noproxy");
    args.push(if socks_proxy.is_some() { "" } else { "*" });
    if let Some(proxy) = socks_proxy {
        args.push("-x");
        args.push(proxy);
    }
    args.push(url);
    args
}

#[cfg(all(test, unix))]
mod service_probe_integration_tests {
    use super::{service_http_outcome, service_probe_curl_args};
    use serde_json::Value;
    use std::io::{BufRead, BufReader};
    use std::path::PathBuf;
    use std::process::{Child, Command, Output, Stdio};

    struct Fixture {
        child: Child,
        tls_port: u16,
        socks_port: u16,
        cert_path: PathBuf,
        hits_path: PathBuf,
    }

    impl Fixture {
        fn start() -> Self {
            let fixture_script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/service_probe_tls_socks.py");
            let mut child = Command::new("python3")
                .arg(fixture_script)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("python3 and the local HTTPS/SOCKS fixture must be available");
            let stdout = child.stdout.take().expect("fixture stdout is piped");
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            reader
                .read_line(&mut line)
                .expect("fixture must publish its ports");
            let metadata: Value =
                serde_json::from_str(&line).expect("fixture must publish valid JSON");
            Self {
                child,
                tls_port: metadata["tls_port"].as_u64().unwrap() as u16,
                socks_port: metadata["socks_port"].as_u64().unwrap() as u16,
                cert_path: PathBuf::from(metadata["cert_path"].as_str().unwrap()),
                hits_path: PathBuf::from(metadata["hits_path"].as_str().unwrap()),
            }
        }

        fn curl(&self, path: &str, proxy: Option<&str>, trust_certificate: bool) -> Output {
            let url = format!("https://localhost:{}{}", self.tls_port, path);
            let args = service_probe_curl_args(&url, proxy);
            let mut command = Command::new("curl");
            command
                .args(&args)
                .env("HTTPS_PROXY", "http://127.0.0.1:1")
                .env("https_proxy", "http://127.0.0.1:1")
                .env("ALL_PROXY", "http://127.0.0.1:1")
                .env("all_proxy", "http://127.0.0.1:1")
                .env("NO_PROXY", "localhost")
                .env("no_proxy", "localhost")
                .env_remove("CURL_CA_BUNDLE")
                .env_remove("SSL_CERT_FILE")
                .env_remove("SSL_CERT_DIR");
            if trust_certificate {
                command.env("CURL_CA_BUNDLE", &self.cert_path);
            }
            command
                .output()
                .expect("curl must be installed for integration tests")
        }

        fn outcome(output: &Output) -> (u16, bool, String) {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let http_code = stdout
                .trim()
                .split('|')
                .next()
                .and_then(|value| value.parse::<u16>().ok())
                .unwrap_or(0);
            let exit_code = output.status.code().unwrap_or(-1);
            let (success, reason) = service_http_outcome(http_code, exit_code);
            (http_code, success, reason)
        }

        fn socks_hits(&self) -> usize {
            std::fs::read(&self.hits_path)
                .map(|data| data.len())
                .unwrap_or(0)
        }

        fn socks_url(&self) -> String {
            format!("socks5h://127.0.0.1:{}", self.socks_port)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    #[test]
    fn direct_https_probe_accepts_a_trusted_completed_2xx_response() {
        let fixture = Fixture::start();
        let output = fixture.curl("/ok", None, true);
        let (code, success, reason) = Fixture::outcome(&output);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(code, 200);
        assert!(success, "{reason}");
    }

    #[test]
    fn invalid_tls_certificate_is_not_reachable() {
        let fixture = Fixture::start();
        let output = fixture.curl("/ok", None, false);
        let (_, success, _) = Fixture::outcome(&output);
        assert!(!success, "an untrusted local certificate must not pass");
        assert_ne!(output.status.code(), Some(0));
    }

    #[test]
    fn http_denials_and_rate_limits_are_not_reachable() {
        let fixture = Fixture::start();
        for (path, expected) in [("/forbidden", 403), ("/rate-limit", 429)] {
            let output = fixture.curl(path, None, true);
            let (code, success, _) = Fixture::outcome(&output);
            assert_eq!(output.status.code(), Some(0));
            assert_eq!(code, expected);
            assert!(!success, "{path} must not be classified as reachable");
        }
    }

    #[test]
    fn redirect_from_https_to_http_is_rejected() {
        let fixture = Fixture::start();
        let output = fixture.curl("/redirect-http", None, true);
        let (_, success, _) = Fixture::outcome(&output);
        assert!(!success, "HTTP downgrade redirect must not pass");
        assert_ne!(output.status.code(), Some(0));
    }

    #[test]
    fn truncated_http_body_is_not_reachable_even_after_200_headers() {
        let fixture = Fixture::start();
        let output = fixture.curl("/truncated", None, true);
        let (code, success, _) = Fixture::outcome(&output);
        assert_eq!(code, 200);
        assert_ne!(output.status.code(), Some(0));
        assert!(
            !success,
            "curl's incomplete-transfer exit code must be honored"
        );
    }

    #[test]
    fn socks5h_is_used_even_when_no_proxy_environment_matches() {
        let fixture = Fixture::start();
        let proxy = fixture.socks_url();
        let output = fixture.curl("/ok", Some(&proxy), true);
        let (code, success, reason) = Fixture::outcome(&output);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(code, 200);
        assert!(success, "{reason}");
        assert!(
            fixture.socks_hits() > 0,
            "the local SOCKS5 proxy must receive the request"
        );
    }

    #[test]
    fn unavailable_socks_proxy_does_not_fall_back_to_direct_path() {
        let fixture = Fixture::start();
        let output = fixture.curl("/ok", Some("socks5h://127.0.0.1:1"), true);
        let (_, success, _) = Fixture::outcome(&output);
        assert!(
            !success,
            "NO_PROXY must not bypass the selected SOCKS proxy"
        );
        assert_ne!(output.status.code(), Some(0));
    }
}

pub(crate) async fn probe_service_target(
    section: String,
    route_type: String,
    raw_domain: String,
    socks_proxy: Option<String>,
) -> Value {
    let Some(clean_domain) = sanitize_probe_host(&raw_domain) else {
        return json!({
            "section": section,
            "route_type": route_type,
            "domain": raw_domain.trim(),
            "ip": "-",
            "dns_ms": 0,
            "tcp_ms": 0,
            "tls_ms": 0,
            "http_ms": 0,
            "status_class": "Invalid Host",
            "success": false,
        });
    };

    let path = match clean_domain.as_str() {
        "www.youtube.com"
        | "cp.cloudflare.com"
        | "www.gstatic.com"
        | "connectivitycheck.gstatic.com" => "/generate_204",
        _ => "/",
    };
    let url = format!("https://{clean_domain}{path}");

    let args = service_probe_curl_args(&url, socks_proxy.as_deref());
    let mut curl_cmd = Command::new("curl");

    let mut last_out = None;
    for attempt in 0..2u8 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_millis(200)).await;
            curl_cmd = Command::new("curl");
        }
        curl_cmd
            .args(&args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        let res = tokio::time::timeout(Duration::from_secs(12), curl_cmd.output()).await;
        let retryable = match &res {
            Ok(Ok(out)) => {
                let code = String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .split('|')
                    .next()
                    .and_then(|s| s.trim().parse::<u16>().ok())
                    .unwrap_or(0);
                code == 0
            }
            _ => true,
        };
        last_out = Some(res);
        if !retryable {
            break;
        }
    }

    match last_out.expect("at least one attempt") {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let mut parts = stdout.trim().split('|');
            let http_code: u16 = parts
                .next()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            let remote_ip = parts
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("-");
            let t_dns = parse_probe_time(parts.next());
            let t_tcp = parse_probe_time(parts.next());
            let t_tls = parse_probe_time(parts.next());
            let t_ttfb = parse_probe_time(parts.next());

            let dns_ms = if t_dns > 0.0 {
                (t_dns * 1000.0).round().max(1.0) as u64
            } else {
                0
            };
            let tcp_ms = if t_tcp > 0.0 {
                ((t_tcp - t_dns).max(0.001) * 1000.0).round() as u64
            } else {
                0
            };
            let tls_ms = if t_tls > 0.0 {
                ((t_tls - t_tcp).max(0.001) * 1000.0).round() as u64
            } else {
                0
            };
            let http_ms = if t_ttfb > 0.0 {
                (t_ttfb * 1000.0).round().max(1.0) as u64
            } else {
                0
            };

            let exit_code = out.status.code().unwrap_or(-1);
            let (success, status_class) = service_http_outcome(http_code, exit_code);

            json!({
                "section": section,
                "route_type": route_type,
                "domain": clean_domain,
                "ip": remote_ip,
                "dns_ms": dns_ms,
                "tcp_ms": tcp_ms,
                "tls_ms": tls_ms,
                "http_ms": http_ms,
                "status_class": status_class,
                "success": success,
            })
        }
        Ok(Err(_)) if socks_proxy.is_some() => json!({
            "section": section,
            "route_type": route_type,
            "domain": clean_domain,
            "ip": "-",
            "dns_ms": 0,
            "tcp_ms": 0,
            "tls_ms": 0,
            "http_ms": 0,
            "status_class": "Proxy probe unavailable",
            "success": false,
        }),
        Ok(Err(_)) => {
            // TCP evidence alone does not establish HTTP availability.
            let dns_start = std::time::Instant::now();
            let addr = tokio::time::timeout(
                Duration::from_secs(2),
                tokio::net::lookup_host((clean_domain.as_str(), 443)),
            )
            .await
            .ok()
            .and_then(Result::ok)
            .and_then(|mut it| it.next());
            let dns_ms = if addr.is_none() {
                0
            } else {
                (dns_start.elapsed().as_millis() as u64).max(1)
            };
            let ip_str = addr
                .map(|a| a.ip().to_string())
                .unwrap_or_else(|| "-".to_string());
            let mut tcp_ms = 0u64;
            let mut reachable = false;
            if let Some(sock) = addr {
                let tcp_start = std::time::Instant::now();
                if let Ok(Ok(_)) = tokio::time::timeout(
                    Duration::from_secs(3),
                    tokio::net::TcpStream::connect(sock),
                )
                .await
                {
                    tcp_ms = (tcp_start.elapsed().as_millis() as u64).max(1);
                    reachable = true;
                }
            }
            json!({
                "section": section,
                "route_type": route_type,
                "domain": clean_domain,
                "ip": ip_str,
                "dns_ms": dns_ms,
                "tcp_ms": tcp_ms,
                "tls_ms": 0,
                "http_ms": 0,
                "status_class": if reachable { "TCP only (HTTP unverified)" } else { "Unreachable" },
                "success": false,
            })
        }
        Err(_) => json!({
            "section": section,
            "route_type": route_type,
            "domain": clean_domain,
            "ip": "-",
            "dns_ms": 0,
            "tcp_ms": 0,
            "tls_ms": 0,
            "http_ms": 0,
            "status_class": "Timeout",
            "success": false,
        }),
    }
}
