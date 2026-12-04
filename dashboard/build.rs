fn main() {
    let info = build_info();
    for page in ["ui/overview.html", "ui/index.html", "ui/sim.html"] {
        stamp_page(page, &info);
    }
}

// ---- Build info: the commit this build came from, logged to the browser console on load ----

fn git(args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").args(args).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

/// "build <short hash> — <subject>", or "unknown" for each part outside a git checkout.
/// Also tells cargo to rerun this script when HEAD moves (commit, checkout, reset).
fn build_info() -> String {
    if let Some(dir) = git(&["rev-parse", "--absolute-git-dir"]) {
        println!("cargo:rerun-if-changed={dir}/HEAD");
        println!("cargo:rerun-if-changed={dir}/logs/HEAD");
    }
    let hash = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let subject = git(&["log", "-1", "--pretty=%s"]).unwrap_or_else(|| "unknown".into());
    format!("build {hash} — {subject}")
}

/// A JS string literal for `s`, safe inside an inline <script>.
fn js_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Writes `src` (an HTML page) to OUT_DIR with a script logging `info` added before </head>.
/// The binary include_str!s that copy instead of the original.
fn stamp_page(src: &str, info: &str) {
    println!("cargo:rerun-if-changed={src}");
    let html = std::fs::read_to_string(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert_eq!(html.matches("</head>").count(), 1, "{src} needs exactly one </head>");
    let script = format!("<script>console.log({});</script>\n</head>", js_string(info));
    let name = std::path::Path::new(src).file_name().unwrap();
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name);
    std::fs::write(out, html.replace("</head>", &script)).unwrap();
}
