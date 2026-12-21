use super::{analyze, parse_line, percentile};
use std::io::Cursor;

const GOOD: &str = r#"127.0.0.1 - - [21/Dec/2026:10:00:01 +0000] "GET /api/items?x=1 HTTP/1.1" 200 123 0.025"#;

#[test]
fn parses_route_status_latency_and_minute() {
    let (route, status, latency, minute) = parse_line(GOOD).unwrap();
    assert_eq!(route, "/api/items");
    assert_eq!(status, 200);
    assert_eq!(latency, Some(0.025));
    assert_eq!(minute.as_deref(), Some("21/Dec/2026:10"));
}

#[test]
fn rejects_broken_records() { assert!(parse_line("not an access log").is_none()); }

#[test]
fn aggregates_and_counts_bad_lines() {
    let input = format!("{GOOD}\n{GOOD}\ninvalid\n");
    let stats = analyze(Cursor::new(input));
    assert_eq!(stats.total, 2);
    assert_eq!(stats.malformed, 1);
    assert_eq!(stats.routes["/api/items"], 2);
}

#[test]
fn percentile_handles_empty_and_single_values() {
    assert_eq!(percentile(&[], 0.95), None);
    assert_eq!(percentile(&[12.0], 0.95), Some(12.0));
    assert_eq!(percentile(&[10.0, 20.0], 0.50), Some(10.0));
}
