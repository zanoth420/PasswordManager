//! Benchmarks the production Argon2id key derivation (`derive_wrapping_key`).
//!
//! Run with the release profile so the measurement matches the shipped app:
//!
//!     cargo run --release --example argon2_benchmark
//!
//! Uses a fixed test password and a fresh random salt for every run.
//! Prints timings and process memory only; derived keys are never printed.

use std::ffi::c_void;
use std::hint::black_box;
use std::time::{Duration, Instant};

use password_manager_lib::crypto::{
    Argon2Params, CURRENT_ARGON2_PARAMS, SUPPORTED_ARGON2_PARAMS, derive_wrapping_key,
    generate_salt,
};

const TEST_PASSWORD: &[u8] = b"benchmark-test-password";
const WARM_UP_RUNS: usize = 3;
const MEASURED_RUNS: usize = 20;

// Mirrors the Windows PROCESS_MEMORY_COUNTERS structure.
#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn K32GetProcessMemoryInfo(
        process: *mut c_void,
        counters: *mut ProcessMemoryCounters,
        size: u32,
    ) -> i32;
}

fn memory_counters() -> ProcessMemoryCounters {
    let mut counters = ProcessMemoryCounters {
        cb: size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };

    let size = counters.cb;
    let succeeded = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
    assert!(succeeded != 0, "K32GetProcessMemoryInfo failed");

    counters
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

// Times one production derivation with a fresh random salt.
fn derive_once(settings: &Argon2Params) -> Duration {
    let salt = generate_salt();

    let start = Instant::now();
    let key =
        derive_wrapping_key(black_box(TEST_PASSWORD), &salt, settings).expect("derivation failed");
    let elapsed = start.elapsed();

    black_box(&key);
    elapsed
}

fn main() {
    if cfg!(debug_assertions) {
        println!("WARNING: debug build; run with --release for meaningful results.\n");
    }

    // Peak working set is process-wide, so benchmark in ascending memory
    // order; each reported peak then belongs to the settings just measured.
    let mut settings_list = SUPPORTED_ARGON2_PARAMS.to_vec();
    settings_list.sort_by_key(|settings| settings.memory_cost);

    let baseline = memory_counters();

    for settings in &settings_list {
        benchmark(settings, &baseline);
    }
}

fn benchmark(settings: &Argon2Params, baseline: &ProcessMemoryCounters) {
    println!(
        "\n=== Argon2id: memory {} KiB ({} MiB), iterations {}, parallelism {}{}",
        settings.memory_cost,
        settings.memory_cost / 1024,
        settings.iterations,
        settings.parallelism,
        if *settings == CURRENT_ARGON2_PARAMS {
            "  [current default]"
        } else {
            ""
        }
    );

    let warm_up: Vec<Duration> = (0..WARM_UP_RUNS).map(|_| derive_once(settings)).collect();

    let mut measured: Vec<Duration> = (0..MEASURED_RUNS).map(|_| derive_once(settings)).collect();
    measured.sort();

    let after = memory_counters();

    let total: Duration = measured.iter().sum();
    let mean = total / MEASURED_RUNS as u32;
    let median = (measured[MEASURED_RUNS / 2 - 1] + measured[MEASURED_RUNS / 2]) / 2;

    println!("First run:                {:.1} ms", ms(warm_up[0]));
    println!(
        "Warm-up runs:             {}",
        warm_up
            .iter()
            .map(|d| format!("{:.1} ms", ms(*d)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!();
    println!("Measured runs: {MEASURED_RUNS}");
    println!("  min    {:.1} ms", ms(measured[0]));
    println!("  median {:.1} ms", ms(median));
    println!("  mean   {:.1} ms", ms(mean));
    println!("  max    {:.1} ms", ms(measured[MEASURED_RUNS - 1]));
    println!();
    println!("Process memory:");
    println!(
        "  working set before:  {:.1} MiB",
        mib(baseline.working_set_size)
    );
    println!(
        "  peak working set:    {:.1} MiB",
        mib(after.peak_working_set_size)
    );
    println!(
        "  peak private commit: {:.1} MiB",
        mib(after.peak_pagefile_usage)
    );
    println!(
        "  peak increase:       {:.1} MiB",
        mib(after.peak_working_set_size - baseline.working_set_size)
    );
}
