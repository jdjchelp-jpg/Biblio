use std::time::Instant;

pub fn fmt_time(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "0:00".to_string();
    }
    let total = secs as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn parse_timestamp(s: &str) -> Option<f64> {
    let mut secs = 0.0;
    for (i, part) in s.trim().split(':').rev().enumerate() {
        let v: f64 = part.parse().ok()?;
        secs += v * 60f64.powi(i as i32);
    }
    Some(secs)
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn run_bench(paths: &[String]) -> i32 {
    if paths.is_empty() {
        println!("usage: biblio bench <file> [file...]");
        return 2;
    }
    let start = Instant::now();
    let mut total_chapters = 0usize;
    let mut total_bytes = 0usize;
    for p in paths {
        let t = Instant::now();
        match crate::chapters::load_chapters(std::path::Path::new(p)) {
            Ok(ch) => {
                total_chapters += ch.len();
                println!("{p}: {} chapters in {:?}", ch.len(), t.elapsed());
                for c in ch.iter().take(5) {
                    println!(
                        "  [{}] {} @ {}",
                        fmt_time(c.start),
                        c.title,
                        fmt_time(c.end)
                    );
                }
            }
            Err(e) => println!("{p}: no chapters ({e})"),
        }
        if let Ok(meta) = std::fs::metadata(p) {
            total_bytes += meta.len() as usize;
        }
    }
    println!(
        "done: {total_chapters} chapters, {:.1} MB, {:?} total, {:?} per file",
        total_bytes as f64 / 1e6,
        start.elapsed(),
        start.elapsed() / paths.len().max(1) as u32
    );
    0
}
