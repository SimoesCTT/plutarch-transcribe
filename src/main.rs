//! Plutarch — offline English speech to text.
//!
//! Rust CLI, std only, zero dependencies. It drives the local speech
//! model runtime installed by `plutarch setup`; audio never leaves the
//! machine.
//!
//! Free demo: one file at a time, plain text, 3 files a day.
//! Pro (US$9/month): batch, word timestamps, SRT/VTT/JSON export, no
//! daily limit. Unlock with the monthly code emailed after payment:
//! `plutarch unlock CODE`. Only SHA-256 hashes of codes ship here.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "1.0.0";
const FREE_FILES_PER_DAY: u32 = 3;
const AUDIO_EXTS: &[&str] = &[
    "wav", "mp3", "m4a", "flac", "ogg", "opus", "aac", "wma", "mp4", "mov", "mkv", "webm",
];

// month -> sha256(unlock code)
const CODE_HASHES: &[(&str, &str)] = &[
    ("2026-12", "7d52ae588fd8416545bd19ceaab8cc3748984fba239fc6637c67dea7f01a0a7f"),
    ("2027-01", "18f32d352cc01006827167f7f51225b63d46ee5be2be66d69b8d22bf7bcc771a"),
    ("2027-02", "7049790b8ccdbbbcc325256b3a0637e9da2e906bc3b3fd5f522e1d5c33d26a84"),
    ("2027-03", "62c10176dcf368d7dee6eb6ede18349d7ab806cefa63acf362dd5983bb18412b"),
    ("2027-04", "c503575b342b57b435e5b580d4cf93499e7fe8e3122f70a8831cfe302efe5e50"),
    ("2027-05", "f17be435f7f7bd8ee3697b07f2ac7bed0c75b3802449645c435d587a4d8a1fbd"),
    ("2027-06", "a523acf4e7db921d54012933d24bf37a07dc48817cab3fa41d816f1d7655f2e3"),
    ("2027-07", "6c587d228fdb233fb8dfc2c2e4c4fe122970bf7e598a9f813202d59f2d2541ff"),
    ("2027-08", "f80c4ea5d6e85d59bac6cb2be54eacced5a1cf087a616cff272e3c9daaacaac5"),
    ("2027-09", "a2e837d2028b9b3fcc67141bd935ae491f2d022b3750693b549962ec71c2c7c4"),
    ("2027-10", "a5c49dd52688e7c9e630b7732be41011f4318cfd3761edf36605ed973a8681f6"),
    ("2027-11", "38e66504a6d968cc35fd1c9d19b64b41424ab5a6faa402544f2f906b95200ba1"),
    ("2027-12", "8f2d4568c50b227e2ca024b58e621a92f985b6f6ad162c4724d9d990fb838e77"),
    ("2028-01", "7dcbe9febab704aa871a9804fa8e4839704308ada747e2d64a5a9bd3978a1c83"),
    ("2028-02", "0b8dc4a8cc8200d88ada50bef662f6f9865a8ba00768265a6a56a0a0b3caa377"),
    ("2028-03", "54be4fb128a8cebeab24374b86be025c41c9110b8da70ac31cb6be63b6c4342a"),
    ("2028-04", "5a1b1bc2371f6c7c60c1782bd59936230960d482b22563cebf7345603f76dcc3"),
    ("2028-05", "e9ddff2cf4b67e539d32d8c44d0b872a157270504adbf657a2ef2107b087ed31"),
    ("2028-06", "1dde997e83c31e88a135bd0211933d565622263438dcb33b09bc2941a06a983e"),
    ("2028-07", "5414681d5666579e5765ef93ccc94d16562b2e892025f2b005c0d9ccc60ccdf0"),
    ("2028-08", "4fbed5fe8fb18104b0f7353eae1351cb288ffb27cc15e8e78f5d4df6c324f6fa"),
    ("2028-09", "40114d2637bd6cd1cc17438f4540534bda201bfb3e09156a06eb718c72a1455b"),
    ("2028-10", "4d4253c5eacdcd91df6260be73747e17e1080df530efd0e2d34f93488d66eb2a"),
    ("2028-11", "574a7a61705db7cbe59b468237ce2aa1d5e3f633a00ce4794b6bd9df872c387e"),
    ("2028-12", "d910b3fce8114a1d9432baf08be718ce31b179e42c60ee183134e5fe63198c61"),
];

// Filled in once the Singapore Stripe link and Payhip listing are live.
const STRIPE_PRO_URL: &str = "https://buy.stripe.com/14AdR2dD1e4pdk56LFbbG0y";
const PAYHIP_URL: &str = "https://payhip.com/b/GyEZo";

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn today() -> (i64, u32, u32) {
    // Civil date from days since epoch (Howard Hinnant's algorithm), UTC.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn this_month() -> String {
    let (y, m, _) = today();
    format!("{y:04}-{m:02}")
}

fn state_dir() -> PathBuf {
    let base = env::var_os("PLUTARCH_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(".plutarch"))
                .unwrap_or_else(|| PathBuf::from(".plutarch"))
        });
    let _ = fs::create_dir_all(&base);
    base
}

fn code_month(code: &str) -> Option<&'static str> {
    let digest = sha256_hex(code.trim().to_uppercase().as_bytes());
    CODE_HASHES
        .iter()
        .find(|(_, hash)| *hash == digest)
        .map(|(month, _)| *month)
}

fn pro_month() -> Option<String> {
    if let Ok(code) = env::var("PLUTARCH_PRO_CODE") {
        if let Some(month) = code_month(&code) {
            if month >= this_month().as_str() {
                return Some(month.to_string());
            }
        }
    }
    let text = fs::read_to_string(state_dir().join("pro.json")).ok()?;
    let month = json_string_field(&text, "month")?;
    if month >= this_month() {
        Some(month)
    } else {
        None
    }
}

fn is_pro() -> bool {
    pro_month().is_some()
}

fn upsell(feature: &str) -> String {
    let mut lines = vec![
        format!("{feature} is a Plutarch Pro feature (US$9/month)."),
        "Pro unlocks: batch transcription, word timestamps, and SRT/VTT/JSON export, with no daily limit.".to_string(),
    ];
    if !STRIPE_PRO_URL.is_empty() {
        lines.push(format!("Subscribe: {STRIPE_PRO_URL}"));
    }
    if !PAYHIP_URL.is_empty() {
        lines.push(format!("Or buy on Payhip: {PAYHIP_URL}"));
    }
    if STRIPE_PRO_URL.is_empty() && PAYHIP_URL.is_empty() {
        lines.push("To subscribe, email amexsimoes@gmail.com and you will be sent the checkout link and your unlock code.".to_string());
    }
    lines.push("After payment you are emailed a monthly unlock code:  plutarch unlock CODE".to_string());
    lines.join("\n")
}

fn free_used_today() -> u32 {
    let (y, m, d) = today();
    let date = format!("{y:04}-{m:02}-{d:02}");
    if let Ok(text) = fs::read_to_string(state_dir().join("usage.json")) {
        if json_string_field(&text, "date").as_deref() == Some(date.as_str()) {
            return json_number_field(&text, "files").unwrap_or(0.0) as u32;
        }
    }
    0
}

fn record_free_file() {
    let (y, m, d) = today();
    let used = free_used_today() + 1;
    let _ = fs::write(
        state_dir().join("usage.json"),
        format!("{{\"date\":\"{y:04}-{m:02}-{d:02}\",\"files\":{used}}}"),
    );
}

// --- minimal JSON reading (runtime --json output) ---

fn json_string_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    parse_json_string(rest).map(|(s, _)| s)
}

fn json_number_field(text: &str, field: &str) -> Option<f64> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn parse_json_string(s: &str) -> Option<(String, usize)> {
    let mut chars = s.char_indices();
    if chars.next()?.1 != '"' {
        return None;
    }
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, i + 1)),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(ch);
                    }
                }
                other => out.push(other),
            },
            _ => out.push(c),
        }
    }
    None
}

#[derive(Debug, Clone)]
struct Segment {
    text: String,
    start: f64,
    end: f64,
}

/// Pull every {"text":..,"start":..,"end":..} object out of the named
/// array in the runtime's JSON. Order of keys is not assumed.
fn parse_segments(json: &str, array: &str) -> Vec<Segment> {
    let needle = format!("\"{array}\"");
    let Some(at) = json.find(&needle) else {
        return Vec::new();
    };
    let Some(open) = json[at..].find('[') else {
        return Vec::new();
    };
    let body = &json[at + open..];
    // find matching close bracket
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut end = body.len();
    for (i, c) in body.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &body[..end];
    let mut segments = Vec::new();
    let mut rest = body;
    while let Some(open) = rest.find('{') {
        let obj = &rest[open..];
        let mut depth = 0i32;
        let mut in_str = false;
        let mut esc = false;
        let mut obj_end = obj.len();
        for (i, c) in obj.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        obj_end = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        let obj = &obj[..obj_end];
        if let (Some(text), Some(start), Some(finish)) = (
            json_string_field(obj, "text"),
            json_number_field(obj, "start"),
            json_number_field(obj, "end"),
        ) {
            segments.push(Segment {
                text,
                start,
                end: finish,
            });
        }
        rest = &rest[open + obj_end..];
    }
    segments
}

fn stamp(seconds: f64, comma: bool) -> String {
    let ms = (seconds * 1000.0).round() as i64;
    let (h, ms) = (ms / 3_600_000, ms % 3_600_000);
    let (m, ms) = (ms / 60_000, ms % 60_000);
    let (s, ms) = (ms / 1000, ms % 1000);
    format!("{h:02}:{m:02}:{s:02}{}{ms:03}", if comma { "," } else { "." })
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Transcript {
    text: String,
    words: Vec<Segment>,
    segments: Vec<Segment>,
}

fn render(t: &Transcript, file: &Path, fmt: &str) -> String {
    match fmt {
        "txt" => format!("{}\n", t.text.trim()),
        "srt" => t
            .segments
            .iter()
            .enumerate()
            .map(|(i, s)| {
                format!(
                    "{}\n{} --> {}\n{}\n",
                    i + 1,
                    stamp(s.start, true),
                    stamp(s.end, true),
                    s.text.trim()
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        "vtt" => {
            let mut out = String::from("WEBVTT\n\n");
            for s in &t.segments {
                out.push_str(&format!(
                    "{} --> {}\n{}\n\n",
                    stamp(s.start, false),
                    stamp(s.end, false),
                    s.text.trim()
                ));
            }
            out
        }
        "json" => {
            let seg = |v: &[Segment]| {
                v.iter()
                    .map(|s| {
                        format!(
                            "{{\"text\":\"{}\",\"start\":{},\"end\":{}}}",
                            json_escape(&s.text),
                            s.start,
                            s.end
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            };
            format!(
                "{{\"file\":\"{}\",\"text\":\"{}\",\"words\":[{}],\"segments\":[{}]}}\n",
                json_escape(&file.display().to_string()),
                json_escape(t.text.trim()),
                seg(&t.words),
                seg(&t.segments)
            )
        }
        _ => unreachable!(),
    }
}

/// Run the local model runtime for one file.
fn run_runtime(file: &Path, fast: bool, detailed: bool) -> Result<Transcript, String> {
    let runtime = env::var("PLUTARCH_RUNTIME").unwrap_or_else(|_| "fermion".to_string());
    let mut cmd = Command::new(&runtime);
    cmd.arg("transcribe").arg("phonon-nano").arg(file);
    if fast {
        cmd.arg("--fast");
    }
    if detailed {
        cmd.arg("--json");
    }
    let output = cmd.output().map_err(|e| {
        format!(
            "The speech runtime is not installed ({e}).\nInstall it with:  plutarch setup"
        )
    })?;
    if !output.status.success() {
        return Err(format!(
            "Runtime failed on {}:\n{}",
            file.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if detailed {
        let words = parse_segments(&stdout, "words");
        let segments = parse_segments(&stdout, "segments");
        let text = json_string_field(&stdout, "text").unwrap_or_else(|| {
            segments
                .iter()
                .map(|s| s.text.trim())
                .collect::<Vec<_>>()
                .join(" ")
        });
        Ok(Transcript {
            text,
            words,
            segments,
        })
    } else {
        Ok(Transcript {
            text: stdout.trim().to_string(),
            words: Vec::new(),
            segments: Vec::new(),
        })
    }
}

fn collect_inputs(inputs: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for raw in inputs {
        let p = PathBuf::from(raw);
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = fs::read_dir(&p)
                .map_err(|e| format!("Cannot read folder {raw}: {e}"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|f| {
                    f.extension()
                        .and_then(|x| x.to_str())
                        .map(|x| AUDIO_EXTS.contains(&x.to_lowercase().as_str()))
                        .unwrap_or(false)
                })
                .collect();
            entries.sort();
            files.extend(entries);
        } else if p.exists() {
            files.push(p);
        } else {
            return Err(format!("No such file: {raw}"));
        }
    }
    Ok(files)
}

fn usage() {
    println!(
        "Plutarch {VERSION} — offline English speech to text

USAGE:
  plutarch setup                     fetch the speech runtime and model
  plutarch transcribe FILE           free demo: one file, plain text, 3/day
  plutarch transcribe FILE --fast    greedy decoding, faster
  plutarch transcribe FILE -o out.txt
  plutarch unlock CODE               unlock Pro (US$9/month)
  plutarch status

PRO:
  plutarch transcribe lecture.mp3 --format srt -o lecture.srt
  plutarch transcribe lecture.mp3 --timestamps --format json
  plutarch transcribe recordings/ --format vtt --output-dir subtitles/

Pro is US$9/month: batch, word timestamps, SRT/VTT/JSON, no daily limit.
Support: amexsimoes@gmail.com"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = run(&args);
    exit(code);
}

fn run(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("plutarch {VERSION}");
            0
        }
        Some("setup") => {
            println!("Fetching the speech runtime (one-time download)...");
            let python = env::var("PLUTARCH_PYTHON").unwrap_or_else(|_| "python3".to_string());
            match Command::new(&python)
                .args(["-m", "pip", "install", "-U", "fermion-research>=0.2.18"])
                .status()
            {
                Ok(status) if status.success() => {
                    println!("Done. Try:  plutarch transcribe your-recording.m4a");
                    0
                }
                Ok(status) => status.code().unwrap_or(1),
                Err(e) => {
                    eprintln!("Could not run {python}: {e}");
                    1
                }
            }
        }
        Some("unlock") => {
            let Some(code) = args.get(1) else {
                eprintln!("Usage: plutarch unlock CODE");
                return 2;
            };
            match code_month(code) {
                None => {
                    eprintln!("That code is not recognised.");
                    2
                }
                Some(month) if month < this_month().as_str() => {
                    eprintln!("That code expired at the end of {month}.");
                    2
                }
                Some(month) => {
                    let _ = fs::write(
                        state_dir().join("pro.json"),
                        format!(
                            "{{\"month\":\"{month}\",\"code_sha256\":\"{}\"}}",
                            sha256_hex(code.trim().to_uppercase().as_bytes())
                        ),
                    );
                    println!("Plutarch Pro unlocked through the end of {month}. Thank you.");
                    0
                }
            }
        }
        Some("status") => {
            match pro_month() {
                Some(month) => println!("Pro: unlocked through the end of {month}."),
                None => {
                    println!(
                        "Free demo: {}/{FREE_FILES_PER_DAY} files used today. Pro is US$9/month (batch, timestamps, SRT/VTT/JSON, no daily limit).",
                        free_used_today()
                    );
                    println!("{}", upsell("Pro"));
                }
            }
            0
        }
        Some("transcribe") => transcribe(&args[1..]),
        _ => {
            usage();
            0
        }
    }
}

fn transcribe(args: &[String]) -> i32 {
    let mut inputs: Vec<String> = Vec::new();
    let mut fast = false;
    let mut timestamps = false;
    let mut fmt = "txt".to_string();
    let mut output: Option<String> = None;
    let mut output_dir: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fast" => fast = true,
            "--timestamps" => timestamps = true,
            "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some(f @ ("txt" | "srt" | "vtt" | "json")) => fmt = f.to_string(),
                    _ => {
                        eprintln!("--format must be txt, srt, vtt or json");
                        return 2;
                    }
                }
            }
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).cloned();
            }
            "--output-dir" => {
                i += 1;
                output_dir = args.get(i).cloned();
            }
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    if inputs.is_empty() {
        eprintln!("Usage: plutarch transcribe FILE [--fast] [--format txt|srt|vtt|json]");
        return 2;
    }
    let files = match collect_inputs(&inputs) {
        Ok(f) if !f.is_empty() => f,
        Ok(_) => {
            eprintln!("No audio files found.");
            return 2;
        }
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let pro = is_pro();
    let detailed = timestamps || fmt != "txt";
    if !pro {
        if files.len() > 1 || output_dir.is_some() {
            eprintln!("{}", upsell("Batch transcription"));
            return 3;
        }
        if detailed {
            eprintln!("{}", upsell("Timestamps and SRT/VTT/JSON export"));
            return 3;
        }
        if free_used_today() >= FREE_FILES_PER_DAY {
            eprintln!("Free demo limit reached: {FREE_FILES_PER_DAY} files a day.");
            eprintln!("{}", upsell("Unlimited transcription"));
            return 3;
        }
    }

    if let Some(dir) = &output_dir {
        let _ = fs::create_dir_all(dir);
    }
    for file in &files {
        let transcript = match run_runtime(file, fast, detailed) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        let rendered = render(&transcript, file, &fmt);
        if let Some(dir) = &output_dir {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let dest = Path::new(dir).join(format!("{stem}.{fmt}"));
            if let Err(e) = fs::write(&dest, &rendered) {
                eprintln!("Cannot write {}: {e}", dest.display());
                return 1;
            }
            eprintln!("{} -> {}", file.display(), dest.display());
        } else if let Some(out) = &output {
            if let Err(e) = fs::write(out, &rendered) {
                eprintln!("Cannot write {out}: {e}");
                return 1;
            }
            eprintln!("Wrote {out}");
        } else {
            print!("{rendered}");
        }
        if !pro {
            record_free_file();
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn unknown_code_rejected() {
        assert!(code_month("PLU-NOPE-NOPE").is_none());
    }

    #[test]
    fn upsell_names_price() {
        assert!(upsell("Batch transcription").contains("US$9/month"));
    }

    #[test]
    fn parse_runtime_json() {
        let json = r#"{"text":"Hello, world.","words":[{"text":"Hello,","start":0.08,"end":0.48},{"text":"world.","start":0.5,"end":0.9}],"segments":[{"text":"Hello, world.","start":0.08,"end":0.9}]}"#;
        let words = parse_segments(json, "words");
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "Hello,");
        let segments = parse_segments(json, "segments");
        assert_eq!(segments.len(), 1);
        let t = Transcript {
            text: "Hello, world.".into(),
            words,
            segments,
        };
        assert!(render(&t, Path::new("a.wav"), "srt").contains("00:00:00,080 --> 00:00:00,900"));
        assert!(render(&t, Path::new("a.wav"), "vtt").starts_with("WEBVTT"));
        assert!(render(&t, Path::new("a.wav"), "json").contains("\"words\""));
    }

    #[test]
    fn stamp_format() {
        assert_eq!(stamp(3661.5, true), "01:01:01,500");
        assert_eq!(stamp(0.08, false), "00:00:00.080");
    }
}
