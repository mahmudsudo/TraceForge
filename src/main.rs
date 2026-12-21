use std::{collections::BTreeMap, env, fs::File, io::{self, BufRead, BufReader}};

#[derive(Default)]
struct Stats {
    total: u64,
    status: [u64; 6],
    malformed: u64,
    routes: BTreeMap<String, u64>,
    latency: Vec<f64>,
    errors_by_minute: BTreeMap<String, u64>,
}

fn parse_line(line: &str) -> Option<(String, u16, Option<f64>, Option<String>)> {
    let start = line.find('"')?;
    let end = line[start + 1..].find('"')? + start + 1;
    let request: Vec<_> = line[start + 1..end].split_whitespace().collect();
    if request.len() != 3 { return None; }
    let target = request[1].split('?').next().unwrap_or(request[1]);
    let route = if target.is_empty() { "/" } else { target };
    let tail: Vec<_> = line[end + 1..].split_whitespace().collect();
    if tail.len() < 2 { return None; }
    let status: u16 = tail[0].parse().ok()?;
    let latency = tail.get(2).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0);
    // The timestamp is bracketed and contains spaces (date + timezone), so
    // taking the last whitespace-delimited token loses the actual date/hour.
    let timestamp = line[..start]
        .rfind('[')
        .and_then(|open| {
            line[open + 1..start]
                .find(']')
                .map(|close| &line[open + 1..open + 1 + close])
        })
        .and_then(|value| {
            let mut parts = value.split(':');
            let date = parts.next()?;
            let hour = parts.next()?;
            if date.is_empty() || hour.len() != 2 || !hour.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some(format!("{date}:{hour}"))
        });
    Some((route.to_string(), status, latency, timestamp))
}

fn percentile(values: &[f64], p: f64) -> Option<f64> {
    if values.is_empty() { return None; }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index = ((sorted.len() as f64 * p).ceil() as usize).saturating_sub(1);
    Some(sorted[index.min(sorted.len() - 1)])
}

fn analyze<R: BufRead>(reader: R) -> Stats {
    let mut stats = Stats::default();
    for line in reader.lines().flatten() {
        if line.trim().is_empty() { continue; }
        let Some((route, code, latency, minute)) = parse_line(&line) else {
            stats.malformed += 1;
            continue;
        };
        stats.total += 1;
        let class = (code / 100) as usize;
        if (1..=5).contains(&class) { stats.status[class] += 1; }
        *stats.routes.entry(route).or_default() += 1;
        if let Some(ms) = latency { stats.latency.push(ms * 1000.0); }
        if code >= 500 {
            if let Some(key) = minute { *stats.errors_by_minute.entry(key).or_default() += 1; }
        }
    }
    stats
}

fn report(s: &Stats) {
    let errors = s.status[4] + s.status[5];
    let rate = if s.total == 0 { 0.0 } else { errors as f64 * 100.0 / s.total as f64 };
    println!("TRACEFORGE · HTTP ACCESS REPORT\n{}", "─".repeat(34));
    println!("Requests       {:>10}", s.total);
    println!("Malformed      {:>10}", s.malformed);
    println!("2xx / 3xx      {:>5} / {:<5}", s.status[2], s.status[3]);
    println!("4xx / 5xx      {:>5} / {:<5}", s.status[4], s.status[5]);
    println!("Error rate     {:>9.2}%", rate);
    if !s.latency.is_empty() {
        println!("Latency p50    {:>8.2} ms", percentile(&s.latency, 0.50).unwrap());
        println!("Latency p95    {:>8.2} ms", percentile(&s.latency, 0.95).unwrap());
        println!("Latency p99    {:>8.2} ms", percentile(&s.latency, 0.99).unwrap());
    } else { println!("Latency        not present in log format"); }
    println!("\nTOP ROUTES");
    let mut routes: Vec<_> = s.routes.iter().collect();
    routes.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    for (route, count) in routes.iter().take(8) { println!("{:>8}  {}", count, route); }
    let spikes: Vec<_> = s.errors_by_minute.iter().filter(|(_, n)| **n >= 3).collect();
    if !spikes.is_empty() {
        println!("\n5XX CLUSTERS (3+ errors/minute)");
        for (minute, count) in spikes { println!("{:>8}  {}", count, minute); }
    }
    if s.total == 0 { println!("\nNo valid requests found."); }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 || args[0] == "--help" || args[0] == "-h" {
        println!("TraceForge — inspect HTTP access logs\n\nUsage: traceforge <FILE|->\n\nReads Apache/Nginx combined logs. An optional third field after status and bytes is request time in seconds (for example, Nginx $request_time). Use - for stdin.");
        return if args.len() == 1 { Ok(()) } else { Err("expected one input file or -".into()) };
    }
    let input: Box<dyn BufRead> = if args[0] == "-" { Box::new(BufReader::new(io::stdin())) }
        else {
            let file = File::open(&args[0]).map_err(|e| format!("{}: {}", args[0], e))?;
            Box::new(BufReader::new(file))
        };
    report(&analyze(input));
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("traceforge: {error}\nTry --help for usage.");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests;
