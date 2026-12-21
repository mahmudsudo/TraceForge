# TraceForge

**Forge clarity from every request.**

TraceForge is a tiny, dependency-free Rust CLI for turning Apache/Nginx combined access logs into an operational snapshot: request volume, HTTP status distribution, error rate, busiest routes, latency percentiles (when present), and minute-level 5xx clusters.

## Discipline

**Code Olympics Winter Championship 2026 — Sprint.** The executable uses only Rust's standard library and stays within the 300-line source budget. Tests, documentation, configuration and sample data are outside the Sprint source-line count.

## Run

Requires Rust 1.70+.

```sh
cargo run --release -- examples/access.log
cargo test
cat examples/access.log | cargo run --release -- -
```

Pass `--help` for usage. A file path is read directly; `-` reads standard input. File errors exit with status 2.

## Input format

The parser accepts the common combined access-log shape:

```text
127.0.0.1 - - [21/Dec/2026:10:00:01 +0000] "GET /api/items?limit=20 HTTP/1.1" 200 1234 0.025
```

The final field is optional request time in **seconds**, as in Nginx `$request_time`. It is converted to milliseconds for percentiles. Without it, latency is reported as unavailable rather than guessed. Query strings are removed when grouping routes. Malformed non-empty records are counted and skipped.

## What it reports

- Total valid requests and malformed records.
- 2xx, 3xx, 4xx and 5xx counts, plus the combined 4xx/5xx error rate.
- The eight busiest routes, grouped without query strings.
- p50, p95 and p99 latency when request-time values exist.
- Minutes containing at least three 5xx responses.

## Design decisions and limits

The parser intentionally targets the common combined-log layout, not every possible custom log format. It expects a quoted three-part request (`METHOD target HTTP-version`), then status and byte-count fields. The optional duration is the third field after the closing quote. Route grouping is literal after stripping the query string; dynamic path segments are not guessed or rewritten. A 5xx cluster is a simple threshold, not a statistical anomaly detector. These choices keep the tool predictable and small.

The report sorts route counts by descending volume, with route name as a stable tie-breaker. Percentiles use the nearest-rank method (`ceil((n - 1) * p)`). Empty input is valid and produces an explicit empty report.

## Tests

Run all parser and aggregation tests with `cargo test`. The suite covers valid parsing, query removal, latency extraction, malformed input, aggregation, and empty/single-value percentile cases.

## AI tool use

ChatGPT assisted with implementation planning, code drafting, and test design. The entrant is responsible for reviewing, understanding and explaining every part of the submitted code. No external AI service or network connection is required at runtime.

## License

MIT. See [LICENSE](LICENSE).
