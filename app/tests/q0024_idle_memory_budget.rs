//! Opt-in Windows idle memory, thread count, and CPU budget eval (F012 AC1–AC3).
//!
//! Run via `just perf` or:
//! `cargo test --locked -p ezeyes --test q0024_idle_memory_budget -- --ignored --nocapture`

#[test]
#[ignore = "needs Windows release binary and no running ezeyes instance"]
fn q0024_idle_memory_budget() -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        Err("q0024_idle_memory_budget is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;

        let out = Command::new("pwsh")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                "scripts/measure_perf.ps1",
                "-Binary",
                "target/release/ezeyes.exe",
                "-SettleSeconds",
                "5",
                "-SampleSeconds",
                "30",
                "-Json",
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR").trim_end_matches("app"))
            .output()
            .map_err(|err| format!("failed to run scripts/measure_perf.ps1 via pwsh: {err}"))?;
        if !out.status.success() {
            return Err(format!(
                "measure_perf.ps1 failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        check_budget(&stdout)
    }
}

#[cfg(target_os = "windows")]
fn check_budget(stdout: &str) -> Result<(), String> {
    const MAX_PRIVATE_BYTES: u64 = 3_670_016; // 3.50 MiB (baseline 4.15 MiB)
    const MAX_WS_BYTES: u64 = 10_485_760; // 10.00 MiB (baseline 14.49 MiB)
    const MAX_THREADS: u64 = 12; // baseline 42 on 32-CPU host
    const MAX_CPU_SINGLE_CORE_PCT: f64 = 0.1;

    let priv_avg = parse_u64(stdout, "private_avg_bytes")?;
    let ws_avg = parse_u64(stdout, "ws_avg_bytes")?;
    let threads_max = parse_u64(stdout, "threads_max")?;
    let cpu_pct = parse_f64(stdout, "cpu_single_core_pct")?;

    if priv_avg > MAX_PRIVATE_BYTES {
        return Err(format!(
            "idle private bytes {priv_avg} exceeded budget {MAX_PRIVATE_BYTES}"
        ));
    }
    if ws_avg > MAX_WS_BYTES {
        return Err(format!(
            "idle working set {ws_avg} exceeded budget {MAX_WS_BYTES}"
        ));
    }
    if threads_max > MAX_THREADS {
        return Err(format!(
            "idle thread count {threads_max} exceeded budget {MAX_THREADS}"
        ));
    }
    if cpu_pct > MAX_CPU_SINGLE_CORE_PCT {
        return Err(format!(
            "idle CPU {cpu_pct}% exceeded budget {MAX_CPU_SINGLE_CORE_PCT}%"
        ));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn parse_u64(json: &str, key: &str) -> Result<u64, String> {
    let needle = format!("\"{key}\":");
    let (_, rest) = json
        .split_once(&needle)
        .ok_or_else(|| format!("missing key {key} in JSON output"))?;
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits
        .parse::<u64>()
        .map_err(|err| format!("failed to parse u64 for {key} ({digits}): {err}"))
}

#[cfg(target_os = "windows")]
fn parse_f64(json: &str, key: &str) -> Result<f64, String> {
    let needle = format!("\"{key}\":");
    let (_, rest) = json
        .split_once(&needle)
        .ok_or_else(|| format!("missing key {key} in JSON output"))?;
    let num: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num.parse::<f64>()
        .map_err(|err| format!("failed to parse f64 for {key} ({num}): {err}"))
}
