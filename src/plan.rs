//! The plan: placement proposal in the four currencies, with the
//! disk gates carried from the old line (v2.1 byte gate, v2.2
//! file-count gate, v2.3 forecast gate — behavior preserved, tests
//! ported) and, from v1.0.2, re-based on the volume the gate
//! actually measures: the old absolute byte thresholds were the
//! Muse VM's staging quota wearing a universal costume. The gate
//! now reads through two lenses — a volume lens (free fraction of
//! the measured volume) and a quota lens (absolute used-bytes
//! ceiling, on only where a node configures it) — plus the file
//! lens, with every threshold read from the node's own config
//! record in state.phext. From v1.0.3 the forecast gate projects
//! the same lenses the gate itself reads: v1.0.2 moved the gate
//! but left the forecast projecting the old absolute ceilings,
//! so on any node whose volume already sat past 95 GB used —
//! every ranch node — the second plan read "FORECAST AMBER,
//! byte AMBER projected in 0.0 days" over a GREEN gate.
//!
//! From v1.7.3 the plan's heavy placements are drawn, not
//! defaulted. Will's fair-dispatch ruling (2026-11-16) ended
//! the hub default the old line carried in code: every BUILD
//! and VIDEO placement named the same ranch node,
//! unconditionally. The eligible roster and the draw seed now
//! arrive as values in GateInputs (the caller reads the
//! roster from the node's config record, key `ranch_roster`);
//! each heavy placement the disk gate does not hold draws the
//! next value of a splitmix64 stream seeded per plan, and the
//! plan receipts the seed, the roster, and every pick, so a
//! plan's placements are reproducible from its receipt. An
//! empty roster queues heavy placements by name — never a
//! silent fallback to the hub.
//
//! From-scratch shape: this module is the pure core. It computes
//! from VALUES — a current disk observation, a history of
//! observations, task rows, a host snapshot — and renders. Where
//! the values come from (the lattice's telemetry series, the task
//! register) is the caller's business; the old line's file-format
//! inputs were its own baggage and are not reproduced here. The
//! plan itself becomes a record in the lattice (current + history);
//! `render` produces the human text that a plan record stores and
//! bare `qexo` prints.

use std::fs;

const VIDEO_TOKENS: &[&str] = &[
    "video", "film", "ffmpeg", "encode", "encoding", "render", "rendering",
    "wavefront", "frame", "frames", "mp4", "mkv", "v14", "v15", "v16", "transcode",
];
const BUILD_TOKENS: &[&str] = &[
    "build", "builds", "compile", "compiler", "cargo", "test", "tests", "testing",
    "benchmark", "bulk", "suite", "phcc",
];

/// The build's own version, from the Cargo manifest — the single
/// source every user-facing version stamp derives from (v1.7.2).
/// Hand-written version literals drifted three releases behind
/// (the "qexo v1.4.0" help/status prints on a v1.7.1 binary);
/// deriving them makes that drift impossible by construction.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PLAN_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Class {
    Video,
    Build,
    Light,
}

impl Class {
    pub fn name(&self) -> &'static str {
        match self {
            Class::Video => "video",
            Class::Build => "build",
            Class::Light => "light",
        }
    }
}

pub fn classify(title: &str, request: &str) -> Class {
    // Cheap prefilter (measured win, plan hot path): scan the raw
    // combined text for any token-word as a substring first; only on
    // a substring hit pay for tokenization. Semantics unchanged
    // from the old line — substring hits that are not whole tokens
    // fall through to the exact token pass.
    let mut combined = String::with_capacity(title.len() + request.len() + 1);
    combined.push_str(title);
    combined.push(' ');
    combined.push_str(request);
    let lower = combined.to_lowercase();
    let any_hit = VIDEO_TOKENS.iter().chain(BUILD_TOKENS.iter()).any(|t| lower.contains(t));
    if !any_hit {
        return Class::Light;
    }
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let has = |set: &[&str]| tokens.iter().any(|t| set.contains(t));
    if has(VIDEO_TOKENS) {
        Class::Video
    } else if has(BUILD_TOKENS) {
        Class::Build
    } else {
        Class::Light
    }
}

/// (MemAvailable MB, loadavg 1min) of the host qexo runs on — a
/// live probe of /proc, as before.
pub fn host_snapshot() -> (f64, f64) {
    let mut avail_mb = 0.0;
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemAvailable:") {
                if let Some(kb) = line.split_whitespace().nth(1) {
                    avail_mb = kb.parse::<f64>().unwrap_or(0.0) / 1024.0;
                }
                break;
            }
        }
    }
    let mut load1 = 0.0;
    if let Ok(loadavg) = fs::read_to_string("/proc/loadavg") {
        if let Some(first) = loadavg.split_whitespace().next() {
            load1 = first.parse::<f64>().unwrap_or(0.0);
        }
    }
    (avail_mb, load1)
}

/// One disk observation: the current reading, and (as history
/// entries) the series the forecast gate rates growth from. In the
/// lattice these are telemetry scrolls; here they are values.
#[derive(Debug, Clone, PartialEq)]
pub struct DiskObs {
    /// Epoch day (days_from_civil) of the observation.
    pub day: i64,
    pub used_gb: f64,
    /// The watcher's own level word ("GREEN"/"AMBER"/"RED"/"?").
    pub level: String,
    pub files: u64,
    /// Top consumers from the disk state (name, GB), largest
    /// first as recorded; empty when the state carries no
    /// consumer list — remediation then names no consumers
    /// rather than inventing them (v1.9.4).
    pub top: Vec<(String, f64)>,
}

/// Parse a `disk top` config value (v1.9.4): comma-separated
/// `name=GB` pairs, e.g. "goals=24.09, cac-dist=13.47".
/// Unparseable pairs are dropped, never guessed.
pub fn parse_top_consumers(v: Option<String>) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    if let Some(v) = v {
        for part in v.split(',') {
            if let Some((name, gb)) = part.split_once('=') {
                let name = name.trim().to_string();
                if !name.is_empty() {
                    if let Ok(gb) = gb.trim().parse::<f64>() {
                        out.push((name, gb));
                    }
                }
            }
        }
    }
    out
}

/// A cached hub-health verdict (v1.9.6): the last hub check's
/// outcome, kept as a value so every consumer reads the same
/// stamped verdict instead of re-probing the hub path. The
/// nightly evaluations of 2026-12-03/04/05 named the gap —
/// sweeps and routers re-diagnosed one known transport state
/// (rc=255, relay timeouts) as a fresh finding all day — and
/// 2026-12-06 ran it again for a full day of router runs.
#[derive(Debug, Clone, PartialEq)]
pub struct HubHealth {
    /// The verdict word: "alive", "dark", or "unverified".
    pub verdict: String,
    /// Epoch day the check was made.
    pub day: i64,
    /// Consecutive dark/unverified checks up to and
    /// including this one.
    pub dark_streak: u32,
    /// The read path that produced the verdict.
    pub probe: String,
}

/// Parse a `hub health` config value (v1.9.6): comma-separated
/// `key=value` pairs, e.g. "verdict=dark, day=20783,
/// dark_streak=2, probe=fleet-ssh". A record with no verdict
/// parses to None — no cached verdict, never invented
/// (the parse_top_consumers discipline, v1.9.4).
pub fn parse_hub_health(v: Option<String>) -> Option<HubHealth> {
    let v = v?;
    let mut h = HubHealth { verdict: String::new(), day: 0, dark_streak: 0, probe: String::new() };
    for part in v.split(',') {
        if let Some((k, val)) = part.split_once('=') {
            let val = val.trim();
            match k.trim() {
                "verdict" => h.verdict = val.to_string(),
                "day" => h.day = val.parse().unwrap_or(0),
                "dark_streak" => h.dark_streak = val.parse().unwrap_or(0),
                "probe" => h.probe = val.to_string(),
                _ => {}
            }
        }
    }
    if h.verdict.is_empty() { None } else { Some(h) }
}

/// The plan's hub-health line (v1.9.6): the cached verdict,
/// its age, and — when the verdict has been dark long
/// enough to act on — the named fallback. Escalation rule:
/// a dark or unverified verdict at dark_streak >= 2 or age
/// >= 1 day names the fallback read path (a direct ranch
/// node or the awsbox relay) and directs consumers to read
/// the cache instead of re-probing per sweep. A first dark
/// check stands as the verdict until the next probe.
pub fn hub_health_line(h: Option<&HubHealth>, today: i64) -> String {
    match h {
        None => "unavailable: no cached verdict \u{2014} probe once, cache the verdict, and read the cache thereafter; a probe-path failure is a transport finding, not a fresh disruption per sweep".to_string(),
        Some(h) => {
            let age = today - h.day;
            if h.verdict == "alive" {
                format!("alive (checked day {}, age {}d, via {})", h.day, age, h.probe)
            } else if h.dark_streak >= 2 || age >= 1 {
                format!("{} (checked day {}, age {}d, {} consecutive dark checks, via {}) \u{2014} ESCALATED: read coordinator status via the fallback path (a direct ranch node or the awsbox relay); do not re-probe the hub path per sweep until the cached verdict is refreshed", h.verdict, h.day, age, h.dark_streak, h.probe)
            } else {
                format!("{} (checked day {}, age {}d, via {}) \u{2014} first dark check; the cached verdict stands until the next scheduled probe", h.verdict, h.day, age, h.probe)
            }
        }
    }
}

/// A cached egress-health verdict (v1.9.8): the last check of
/// the VM->ranch transport path (the egress proxy), kept as a
/// value so every consumer reads the same stamped verdict
/// instead of re-probing the path. The 2026-12-08 egress
/// outage ran ~16:53-18:29 CST: twelve straight failed checks
/// each re-derived the same dead transport, and dependent
/// work (hop-500 staging, the meter sync, mail) discovered
/// the outage independently. hub_health (v1.9.6) caches the
/// hub's verdict; the path itself had none.
#[derive(Debug, Clone, PartialEq)]
pub struct EgressHealth {
    /// The verdict word: "ok", "degraded", or "down".
    pub verdict: String,
    /// Epoch day the check was made.
    pub day: i64,
    /// Consecutive failed checks up to and including this one.
    pub fail_streak: u32,
    /// The probe that produced the verdict.
    pub probe: String,
}

/// Parse an `egress health` config value (v1.9.8):
/// comma-separated `key=value` pairs, e.g. "verdict=down,
/// day=20784, fail_streak=12, probe=egress-proxy". A record
/// with no verdict parses to None — no cached verdict,
/// never invented (the parse_hub_health discipline, v1.9.6).
pub fn parse_egress_health(v: Option<String>) -> Option<EgressHealth> {
    let v = v?;
    let mut h = EgressHealth { verdict: String::new(), day: 0, fail_streak: 0, probe: String::new() };
    for part in v.split(',') {
        if let Some((k, val)) = part.split_once('=') {
            let val = val.trim();
            match k.trim() {
                "verdict" => h.verdict = val.to_string(),
                "day" => h.day = val.parse().unwrap_or(0),
                "fail_streak" => h.fail_streak = val.parse().unwrap_or(0),
                "probe" => h.probe = val.to_string(),
                _ => {}
            }
        }
    }
    if h.verdict.is_empty() { None } else { Some(h) }
}

/// The plan's egress-health line (v1.9.8): the cached
/// verdict, its age, and the retry discipline. A "down"
/// verdict names the action at once — the outage is a
/// transport finding, stated once: stop re-probing, retry
/// once per epoch boundary, hold dependent dispatches
/// until the cached verdict is refreshed. A "degraded"
/// verdict (failures, not yet a streak) carries the same
/// retry discipline without the hold. "ok" stands plain.
pub fn egress_health_line(h: Option<&EgressHealth>, today: i64) -> String {
    match h {
        None => "unavailable: no cached verdict \u{2014} probe once, cache the verdict, and read the cache thereafter; an egress failure is a transport finding, not a fresh disruption per check".to_string(),
        Some(h) => {
            let age = today - h.day;
            if h.verdict == "ok" {
                format!("ok (checked day {}, age {}d, via {})", h.day, age, h.probe)
            } else if h.verdict == "down" {
                format!("down (checked day {}, age {}d, {} consecutive failed checks, via {}) \u{2014} DOWN: stop re-probing; retry once per epoch boundary; hold ranch-dependent dispatches until the cached verdict is refreshed", h.day, age, h.fail_streak, h.probe)
            } else {
                format!("{} (checked day {}, age {}d, {} consecutive failed checks, via {}) \u{2014} retry once per epoch boundary and read the cache between retries; do not re-probe per check", h.verdict, h.day, age, h.fail_streak, h.probe)
            }
        }
    }
}

/// A cached scheduler-load census (v1.9.9): the enabled-job
/// count and the worst-minute cadence pile-up on the node
/// that runs the scheduler, kept as a value so the plan
/// judges the scheduler as a currency instead of discovering
/// its cost per incident. On 2026-12-10 the hatch scheduler
/// held ~110 enabled jobs and the VM ran load 4.64 on 4
/// cores; the thinning that followed (staggering, removals)
/// was ordered by hand because no gate named the scheduler
/// as spent. The disk gate judges bytes and files; hub and
/// egress health cache their verdicts; the scheduler \u{2014} a
/// CPU/inference currency, spent in collisions \u{2014} had no
/// census and no lines.
#[derive(Debug, Clone, PartialEq)]
pub struct SchedulerLoad {
    /// Enabled scheduled jobs in the census.
    pub jobs: u64,
    /// The most jobs due in any single minute of the cadence.
    pub pileup: u64,
    /// Epoch day the census was taken.
    pub day: i64,
    /// Who counted (e.g. "cron-registry").
    pub source: String,
}

/// Parse a `scheduler load` config value (v1.9.9):
/// comma-separated `key=value` pairs, e.g. "jobs=110,
/// pileup=14, day=20790, source=cron-registry". A record
/// with no job count parses to None \u{2014} no census, never
/// invented (the parse_hub_health discipline, v1.9.6). A
/// census of zero jobs is a real census and parses.
pub fn parse_scheduler_load(v: Option<String>) -> Option<SchedulerLoad> {
    let v = v?;
    let mut jobs: Option<u64> = None;
    let mut l = SchedulerLoad { jobs: 0, pileup: 0, day: 0, source: String::new() };
    for part in v.split(',') {
        if let Some((k, val)) = part.split_once('=') {
            let val = val.trim();
            match k.trim() {
                "jobs" => jobs = val.parse().ok(),
                "pileup" => l.pileup = val.parse().unwrap_or(0),
                "day" => l.day = val.parse().unwrap_or(0),
                "source" => l.source = val.to_string(),
                _ => {}
            }
        }
    }
    jobs.map(|j| {
        l.jobs = j;
        l
    })
}

/// The plan's scheduler-load line (v1.9.9): the census, its
/// age, and the gate's word on it. The lines are the disk
/// gate's AMBER/RED discipline applied to the scheduler:
/// the worse of the two lenses (enabled jobs, worst-minute
/// pile-up) names the level, judged against GateConfig's
/// scheduler thresholds. AMBER names the staggering duty;
/// RED names the stop \u{2014} no new jobs until a thinning pass
/// retires or staggers the pile-up. No census degrades to
/// "unavailable" with the count-once-cache-thereafter
/// instruction (the hub/egress discipline).
pub fn scheduler_load_line(l: Option<&SchedulerLoad>, cfg: &GateConfig, today: i64) -> String {
    match l {
        None => "unavailable: no cached census \u{2014} count enabled jobs and the worst-minute pile-up once, cache the census, and read the cache thereafter; an uncounted scheduler is an unjudged currency".to_string(),
        Some(l) => {
            let age = today - l.day;
            let job_sev = if l.jobs >= cfg.sched_red_jobs {
                2
            } else if l.jobs >= cfg.sched_amber_jobs {
                1
            } else {
                0
            };
            let pile_sev = if l.pileup >= cfg.sched_red_pileup {
                2
            } else if l.pileup >= cfg.sched_amber_pileup {
                1
            } else {
                0
            };
            let level = gate_word(job_sev.max(pile_sev));
            let census = format!(
                "{} enabled jobs, worst minute carries {} (census day {}, age {}d, via {})",
                l.jobs, l.pileup, l.day, age, l.source
            );
            match level {
                "RED" => format!("{} \u{2014} {} \u{2014} RED: no new jobs until a thinning pass retires or staggers the pile-up; the scheduler is a CPU/inference currency and it is overdrawn", level, census),
                "AMBER" => format!("{} \u{2014} {} \u{2014} stagger new jobs onto quiet minutes before adding more; the scheduler is a CPU/inference currency and it is spent like one", level, census),
                _ => format!("{} \u{2014} {}", level, census),
            }
        }
    }
}

/// A cached bounded-capture verdict (v1.9.10): the last
/// diagnosis of a run-scoped capture class (a Jenkins
/// screenshot/capture run, tagged e.g. nf-run-b416), kept
/// as a value so every consumer reads the same stamped
/// verdict instead of re-diagnosing the capture per wake.
/// The nightly evaluations of 2026-12-11 and 2026-12-12
/// named the gap — every Lumora wake re-diagnosed the
/// same bounded-capture class from scratch (~10 diagnoses
/// on 2026-12-11; b394/b396/b397 on 2026-12-12, b397 twice)
/// — and 2026-12-13 ran it again (nf-run-b416, EE 4516).
/// hub_health (v1.9.6) caches the hub's verdict and
/// egress_health (v1.9.8) the path's; a capture class had
/// neither a verdict nor an expiry.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureVerdict {
    /// The verdict word: "accounted", "expired", or "unknown".
    pub verdict: String,
    /// The run-scoped capture tag (e.g. "nf-run-b416").
    pub tag: String,
    /// The capture's age in seconds at the last diagnosis.
    pub age_s: u64,
    /// The capture's bound in seconds (the survivor cap).
    pub bound_s: u64,
    /// The read path that produced the verdict.
    pub probe: String,
}

/// Parse a `capture verdict` config value (v1.9.10):
/// comma-separated `key=value` pairs, e.g.
/// "verdict=accounted, tag=nf-run-b416, age_s=357,
/// bound_s=1800, probe=lumora-lane-d". A record with no
/// verdict or no tag parses to None — no cached verdict,
/// never invented (the parse_hub_health discipline,
/// v1.9.6). bound_s defaults to the 1,800 s survivor cap.
pub fn parse_capture_verdict(v: Option<String>) -> Option<CaptureVerdict> {
    let v = v?;
    let mut c = CaptureVerdict { verdict: String::new(), tag: String::new(), age_s: 0, bound_s: 1800, probe: String::new() };
    for part in v.split(',') {
        if let Some((k, val)) = part.split_once('=') {
            let val = val.trim();
            match k.trim() {
                "verdict" => c.verdict = val.to_string(),
                "tag" => c.tag = val.to_string(),
                "age_s" => c.age_s = val.parse().unwrap_or(0),
                "bound_s" => c.bound_s = val.parse().unwrap_or(1800),
                "probe" => c.probe = val.to_string(),
                _ => {}
            }
        }
    }
    if c.verdict.is_empty() || c.tag.is_empty() { None } else { Some(c) }
}

/// The plan's capture-verdict line (v1.9.10): the cached
/// verdict, the tag, and its age against the bound. An
/// "accounted" verdict inside its bound reads as accounted
/// — consumers read the cache and do not re-diagnose
/// the capture. An accounted verdict past its bound, or an
/// "expired" verdict, names the turn: the capture has
/// outlived the class that excused it, so it is a new
/// incident and its spawner is named. "unknown" stands
/// plain: diagnose once, then cache.
pub fn capture_verdict_line(c: Option<&CaptureVerdict>) -> String {
    match c {
        None => "unavailable: no cached verdict \u{2014} diagnose the first capture of a tag once, cache the verdict, and read the cache thereafter; a registered bounded capture is a known class, not a fresh incident per wake".to_string(),
        Some(c) => {
            if c.verdict == "accounted" && c.age_s <= c.bound_s {
                format!("{}: accounted (age {}s of {}s bound, via {}) \u{2014} read the cached verdict; do not re-diagnose this capture", c.tag, c.age_s, c.bound_s, c.probe)
            } else if c.verdict == "accounted" || c.verdict == "expired" {
                format!("{}: EXPIRED (age {}s past the {}s bound, via {}) \u{2014} the capture has outlived its bound; treat it as a new incident and name its spawner", c.tag, c.age_s, c.bound_s, c.probe)
            } else {
                format!("{}: {} (age {}s of {}s bound, via {}) \u{2014} no verdict stands for this tag; diagnose once and cache the verdict", c.tag, c.verdict, c.age_s, c.bound_s, c.probe)
            }
        }
    }
}

/// A cached bars verdict (v1.9.11): the last full bars run's
/// outcome for one candidate (the Softmax ship bars: validation,
/// identity, census, exactness, paired), kept as a value so
/// every cycle check reads the same stamped verdict instead of
/// re-running the suite. On 2026-12-15 the v82 candidate's bars
/// were re-verified live on rock-mountain at EE 4791, 4796,
/// 4800, 4804, 4808, 4813, 4817, and 4821 — the identical
/// verdict every time (validation PASS; identity FAIL, TLM
/// 0eba3da3 vs NOTLM b841a5c3 on complete 5,000-game sets;
/// census stall=1, rule0a=79, rule0b=10; exactness PASS; paired
/// 49/46), the ship held solely on the identity leg — while
/// the one act that could move the hold, the game-by-game
/// diagnosis of the two identity sets, had not been run.
/// hub_health (v1.9.6) caches the hub's verdict, egress_health
/// (v1.9.8) the path's, capture_verdict (v1.9.10) a capture's;
/// a bars verdict had no cache, so its cost was paid per cycle
/// and its owed diagnosis stayed unnamed.
#[derive(Debug, Clone, PartialEq)]
pub struct BarsVerdict {
    /// The verdict word: "held" or "passed".
    pub verdict: String,
    /// The candidate the bars judged (e.g. "emise-cac-v82").
    pub candidate: String,
    /// The leg the verdict turns on (e.g. "identity" — the
    /// holding leg when held, the last leg cleared when passed).
    pub leg: String,
    /// The verdict's evidence in one line, semicolon-separated
    /// (the config value is comma-separated, so the detail
    /// carries no commas), e.g. "validation PASS; identity
    /// FAIL tlm=0eba3da3 notlm=b841a5c3 complete-5000;
    /// census stall=1 rule0a=79 rule0b=10; exactness PASS;
    /// paired 49/46".
    pub detail: String,
    /// Epoch day the bars were run.
    pub day: i64,
    /// The node / route that produced the verdict.
    pub probe: String,
}

/// Parse a `bars verdict` config value (v1.9.11):
/// comma-separated `key=value` pairs, e.g. "verdict=held,
/// candidate=emise-cac-v82, leg=identity, detail=validation
/// PASS; identity FAIL tlm=0eba3da3 notlm=b841a5c3, day=20797,
/// probe=rock-mountain". A record with no verdict or no
/// candidate parses to None — no cached verdict, never
/// invented (the parse_hub_health discipline, v1.9.6).
pub fn parse_bars_verdict(v: Option<String>) -> Option<BarsVerdict> {
    let v = v?;
    let mut b = BarsVerdict { verdict: String::new(), candidate: String::new(), leg: String::new(), detail: String::new(), day: 0, probe: String::new() };
    for part in v.split(',') {
        if let Some((k, val)) = part.split_once('=') {
            let val = val.trim();
            match k.trim() {
                "verdict" => b.verdict = val.to_string(),
                "candidate" => b.candidate = val.to_string(),
                "leg" => b.leg = val.to_string(),
                "detail" => b.detail = val.to_string(),
                "day" => b.day = val.parse().unwrap_or(0),
                "probe" => b.probe = val.to_string(),
                _ => {}
            }
        }
    }
    if b.verdict.is_empty() || b.candidate.is_empty() { None } else { Some(b) }
}

/// The plan's bars-verdict line (v1.9.11): the cached verdict,
/// its age, and the act it names. A "held" verdict reads as
/// held — consumers read the cache and do not re-run the
/// bars per cycle; the owed act is the diagnosis of the
/// holding leg, not another verification of the same bars.
/// A "passed" verdict stands plain. No cached verdict
/// degrades to "unavailable" with the run-once-cache-thereafter
/// instruction (the hub/egress discipline).
pub fn bars_verdict_line(b: Option<&BarsVerdict>, today: i64) -> String {
    match b {
        None => "unavailable: no cached verdict — run the bars once, cache the verdict, and read the cache thereafter; an unchanged bars verdict re-run per cycle is inference and compute spent re-proving a verdict that has not moved".to_string(),
        Some(b) => {
            let age = today - b.day;
            if b.verdict == "held" {
                format!("{}: HELD on the {} leg (checked day {}, age {}d, via {}) — {} — read the cached verdict; do not re-run the bars per cycle: the owed act is the diagnosis of the {} leg, not another verification", b.candidate, b.leg, b.day, age, b.probe, b.detail, b.leg)
            } else if b.verdict == "passed" {
                format!("{}: passed (checked day {}, age {}d, via {}) — {}", b.candidate, b.day, age, b.probe, b.detail)
            } else {
                format!("{}: {} on the {} leg (checked day {}, age {}d, via {}) — {} — no verdict stands for this candidate; run the bars once and cache the verdict", b.candidate, b.verdict, b.leg, b.day, age, b.probe, b.detail)
            }
        }
    }
}

/// A volume as the probe measures it: the filesystem under a
/// named root, in bytes. The gate judges THIS volume — not a
/// quota remembered from another machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Volume {
    /// The measured root (its volume is what was measured).
    pub root: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    /// Bytes available to an unprivileged writer (statvfs f_bavail;
    /// on Windows, GetDiskFreeSpaceExW's caller-available figure).
    pub free_bytes: u64,
}

impl Volume {
    /// Free space as a percentage of the whole volume.
    pub fn free_pct(&self) -> f64 {
        if self.total_bytes == 0 {
            return 100.0;
        }
        self.free_bytes as f64 * 100.0 / self.total_bytes as f64
    }
}

/// The gate's thresholds, read from the node's config record in
/// state.phext (homeland 9.9.9/9.9.9/9.9.9). Absent keys mean the
/// defaults — the defaults are the volume lens only: a ranch
/// volume is judged by its own free fraction, and no absolute
/// ceiling applies until a node writes one into its config.
#[derive(Debug, Clone, PartialEq)]
pub struct GateConfig {
    pub volume_on: bool,
    /// Volume lens: AMBER when free < this % of total.
    pub free_amber_pct: f64,
    /// Volume lens: RED when free < this % of total.
    pub free_red_pct: f64,
    pub quota_on: bool,
    /// Quota lens: AMBER at this many GB used (decimal, telemetry GB).
    pub quota_amber_gb: f64,
    /// Quota lens: RED at this many GB used.
    pub quota_red_gb: f64,
    /// File lens: AMBER at this many files under the staging root.
    pub file_amber: u64,
    /// File lens: RED at this many files.
    pub file_red: u64,
    /// Scheduler lens (v1.9.9): AMBER at this many enabled jobs.
    pub sched_amber_jobs: u64,
    /// Scheduler lens: RED at this many enabled jobs.
    pub sched_red_jobs: u64,
    /// Scheduler lens: AMBER when the worst minute carries this many jobs.
    pub sched_amber_pileup: u64,
    /// Scheduler lens: RED when the worst minute carries this many jobs.
    pub sched_red_pileup: u64,
}

impl Default for GateConfig {
    fn default() -> Self {
        GateConfig {
            volume_on: true,
            free_amber_pct: 25.0,
            free_red_pct: 10.0,
            quota_on: false,
            quota_amber_gb: 95.0,
            quota_red_gb: 102.0,
            file_amber: 1_100_000,
            file_red: 1_300_000,
            sched_amber_jobs: 60,
            sched_red_jobs: 100,
            sched_amber_pileup: 4,
            sched_red_pileup: 8,
        }
    }
}

impl GateConfig {
    /// Build from a config record via a field lookup (the record's
    /// `key: value` lines; the caller supplies the reader so this
    /// module stays free of lattice mechanics). Keys:
    /// volume_lens, disk_gate_free_amber_pct, disk_gate_free_red_pct,
    /// quota_lens, quota_amber_gb, quota_red_gb, file_amber, file_red,
    /// scheduler_gate_amber_jobs, scheduler_gate_red_jobs,
    /// scheduler_gate_amber_pileup, scheduler_gate_red_pileup.
    pub fn from_lookup<F: Fn(&str) -> Option<String>>(get: F) -> GateConfig {
        let mut cfg = GateConfig::default();
        let on = |v: &str| v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true");
        if let Some(v) = get("volume_lens") {
            cfg.volume_on = on(&v);
        }
        if let Some(v) = get("disk_gate_free_amber_pct").and_then(|s| s.parse().ok()) {
            cfg.free_amber_pct = v;
        }
        if let Some(v) = get("disk_gate_free_red_pct").and_then(|s| s.parse().ok()) {
            cfg.free_red_pct = v;
        }
        if let Some(v) = get("quota_lens") {
            cfg.quota_on = on(&v);
        }
        if let Some(v) = get("quota_amber_gb").and_then(|s| s.parse().ok()) {
            cfg.quota_amber_gb = v;
        }
        if let Some(v) = get("quota_red_gb").and_then(|s| s.parse().ok()) {
            cfg.quota_red_gb = v;
        }
        if let Some(v) = get("file_amber").and_then(|s| s.parse().ok()) {
            cfg.file_amber = v;
        }
        if let Some(v) = get("file_red").and_then(|s| s.parse().ok()) {
            cfg.file_red = v;
        }
        if let Some(v) = get("scheduler_gate_amber_jobs").and_then(|s| s.parse().ok()) {
            cfg.sched_amber_jobs = v;
        }
        if let Some(v) = get("scheduler_gate_red_jobs").and_then(|s| s.parse().ok()) {
            cfg.sched_red_jobs = v;
        }
        if let Some(v) = get("scheduler_gate_amber_pileup").and_then(|s| s.parse().ok()) {
            cfg.sched_amber_pileup = v;
        }
        if let Some(v) = get("scheduler_gate_red_pileup").and_then(|s| s.parse().ok()) {
            cfg.sched_red_pileup = v;
        }
        cfg
    }
}

/// Everything the gate needs beyond the observations: the volume
/// the probe measured (None when the probe could not read one),
/// the root the file count was taken under, and the thresholds.
#[derive(Debug, Clone, PartialEq)]
pub struct GateInputs {
    pub volume: Option<Volume>,
    pub files_root: String,
    pub config: GateConfig,
    /// The eligible ranch roster for heavy placements
    /// (v1.7.3): node names the caller read from its config
    /// record (key `ranch_roster`). Eligibility — reachability,
    /// load/temperature gates, resident agents, data locality —
    /// is the caller's to judge (SPEC §6); the plan draws over
    /// the roster it is given and receipts what it was given.
    /// Empty means no eligible node: heavy placements queue
    /// by name, never default to a hub.
    pub roster: Vec<String>,
    /// Seed for this plan's fair draw (v1.7.3). The caller
    /// supplies a per-plan seed (wall-clock nanos); tests
    /// supply fixed seeds, so a plan is reproducible from
    /// its receipt.
    pub draw_seed: u64,
    /// The cached hub-health verdict (v1.9.6), read by the
    /// caller from its config record (`hub health`); None
    /// when no verdict has been cached.
    pub hub_health: Option<HubHealth>,
    /// The cached egress-health verdict (v1.9.8), read by
    /// the caller from its config record (`egress health`);
    /// None when no verdict has been cached.
    pub egress_health: Option<EgressHealth>,
    /// The cached scheduler-load census (v1.9.9), read by
    /// the caller from its config record (`scheduler load`);
    /// None when no census has been cached.
    pub scheduler_load: Option<SchedulerLoad>,
    /// The cached bounded-capture verdict (v1.9.10), read by
    /// the caller from its config record (`capture verdict`);
    /// None when no verdict has been cached.
    pub capture_verdict: Option<CaptureVerdict>,
    /// The cached bars verdict (v1.9.11), read by the
    /// caller from its config record (`bars verdict`); None
    /// when no verdict has been cached.
    pub bars_verdict: Option<BarsVerdict>,
}

/// The gate's verdict, with its reasons kept as text: which lens
/// fired and the numbers it fired on. The plan renders these; a
/// gate that cannot say why it fired is a gate no one can argue
/// with — or trust.
#[derive(Debug, Clone, PartialEq)]
pub struct GateEval {
    pub byte_gate: String,
    pub file_gate: String,
    pub disk_gate: String,
    /// Why the byte half reads as it does, lens by lens.
    pub byte_detail: String,
    /// The file half, with the counted root named.
    pub file_detail: String,
    /// The firing lens's reason (the worse half's detail).
    pub reason: String,
    /// The directive line for the combined gate (pre-forecast).
    pub action: String,
}

fn sev(g: &str) -> i32 {
    match g {
        "RED" => 2,
        "AMBER" => 1,
        _ => 0,
    }
}

fn gate_word(s: i32) -> &'static str {
    match s {
        2 => "RED",
        1 => "AMBER",
        _ => "GREEN",
    }
}

fn separated(digits: &str) -> String {
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Format bytes as GiB (2^30) with thousands separators — the
/// units `df -h` speaks, labeled so no one has to guess.
pub fn fmt_gib(bytes: u64) -> String {
    let gib = bytes as f64 / 1_073_741_824.0;
    let whole = gib.round() as u64;
    format!("{} GiB", separated(&whole.to_string()))
}

/// Format a count with thousands separators (1,100,000).
pub fn fmt_count(n: u64) -> String {
    separated(&n.to_string())
}

/// Evaluate the disk gate from values: the current observation,
/// the measured volume, the file count's root, the thresholds.
/// Byte half = the worse of the lenses that are ON; disk gate =
/// the worse of byte and file halves. The observation's own level
/// word is NOT consulted: since the telemetry series is qexo's
/// own, the level recorded with an observation is this very
/// evaluation's output (the caller stamps it), not an input.
pub fn evaluate_gate(current: &DiskObs, vol: Option<&Volume>, files_root: &str, cfg: &GateConfig) -> GateEval {
    let mut byte_sev = 0;
    let mut byte_parts: Vec<String> = Vec::new();
    if cfg.volume_on {
        if let Some(v) = vol {
            let free_pct = v.free_pct();
            let s = if free_pct < cfg.free_red_pct {
                2
            } else if free_pct < cfg.free_amber_pct {
                1
            } else {
                0
            };
            byte_sev = byte_sev.max(s);
            byte_parts.push(format!(
                "volume lens: {:.0}% free of {} (AMBER under {:.0}% free, RED under {:.0}%)",
                free_pct,
                fmt_gib(v.total_bytes),
                cfg.free_amber_pct,
                cfg.free_red_pct
            ));
        } else {
            byte_parts.push("volume lens: no volume reading available".to_string());
        }
    }
    if cfg.quota_on {
        let s = if current.used_gb >= cfg.quota_red_gb {
            2
        } else if current.used_gb >= cfg.quota_amber_gb {
            1
        } else {
            0
        };
        byte_sev = byte_sev.max(s);
        byte_parts.push(format!(
            "quota lens: {:.2} GB used (AMBER at {:.0} GB, RED at {:.0} GB ceiling)",
            current.used_gb, cfg.quota_amber_gb, cfg.quota_red_gb
        ));
    }
    if byte_parts.is_empty() {
        byte_parts.push("no byte lens configured".to_string());
    }
    let byte_gate = gate_word(byte_sev).to_string();
    let byte_detail = byte_parts.join("; ");

    let file_sev = if current.files >= cfg.file_red {
        2
    } else if current.files >= cfg.file_amber {
        1
    } else {
        0
    };
    let file_gate = gate_word(file_sev).to_string();
    let file_detail = format!(
        "{} files under {} (AMBER at {}, RED at {})",
        current.files, files_root, cfg.file_amber, cfg.file_red
    );

    let (disk_gate, reason) = if file_sev > byte_sev {
        (file_gate.clone(), file_detail.clone())
    } else {
        (byte_gate.clone(), byte_detail.clone())
    };
    let root = vol.map(|v| v.root.as_str()).unwrap_or(files_root);
    // v1.9.1 (designed as v1.8.8, 2026-11-26): the action names
    // the firing half. When the file half is strictly worse,
    // byte remediation does not clear the gate — November
    // proved the halves independent (wavefront bytes fell
    // 31.73 GB -> ~9.69 GB while the file count kept climbing
    // past AMBER to 1,220,773 on 2026-11-27) — so the action
    // directs file-count remediation explicitly. When the
    // byte half fires (or ties), the legacy text is unchanged.
    let action = if file_sev > byte_sev {
        match disk_gate.as_str() {
            "RED" => format!(
                "HOLD all new heavy placements — file count is the binding half: prune or consolidate file-heavy trees under {} until the file gate clears ({})",
                root, reason
            ),
            "AMBER" => format!(
                "no new file-heavy staging under {} — file count is the binding half: prune or consolidate file-heavy trees and keep heavy execution ranch-only until the file gate clears ({})",
                root, reason
            ),
            _ => format!("staging within headroom ({})", byte_detail),
        }
    } else {
        match disk_gate.as_str() {
            "RED" => format!(
                "HOLD all new heavy placements — stage nothing under {} until the disk gate clears ({})",
                root, reason
            ),
            "AMBER" => format!(
                "no new staging under {} — heavy execution ranch-only until the disk gate clears ({})",
                root, reason
            ),
            _ => format!("staging within headroom ({})", byte_detail),
        }
    };
    GateEval { byte_gate, file_gate, disk_gate, byte_detail, file_detail, reason, action }
}

/// A task row as the planner consumes it.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskInput {
    pub coordinate: String,
    pub title: String,
    pub request: String,
}

/// A one-interval growth spike (v1.9.7): the latest
/// interval's rates against the median of the prior
/// intervals in the forecast window (the baseline). The
/// median rates the crossings and, by design (v1.2.1),
/// a single-interval spike moves it not at all — correct
/// for projections, blind for noticing. The 2026-12-07
/// interval grew +35,769 files (~2.7x the recent rate)
/// while the projected crossings barely moved: a spike
/// day read as a trend point. The spike is reported
/// beside the projections, never folded into them.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowthSpike {
    /// Latest interval's file rate (files/day).
    pub latest_files_per_day: f64,
    /// Latest interval's byte rate (GB/day).
    pub latest_gb_per_day: f64,
    /// Baseline file rate: median of the prior intervals.
    pub baseline_files_per_day: f64,
    /// Baseline byte rate: median of the prior intervals.
    pub baseline_gb_per_day: f64,
    /// The largest latest/baseline multiple among the
    /// lenses that spiked (0.0 when a spiking lens's
    /// baseline was flat or falling, so no multiple
    /// exists to state).
    pub multiple: f64,
    /// Which lenses spiked.
    pub files: bool,
    pub bytes: bool,
}

/// Spike thresholds (v1.9.7). A lens spikes when its
/// latest rate reaches GROWTH_SPIKE_MULTIPLE times its
/// baseline AND clears its absolute floor. The multiple
/// keeps a spike a spike (a departure from the series'
/// own recent behaviour, not a fixed size); the floor
/// keeps a tiny baseline from manufacturing one out of
/// noise (3x of almost nothing is almost nothing).
pub const GROWTH_SPIKE_MULTIPLE: f64 = 2.5;
pub const GROWTH_SPIKE_MIN_FILES_PER_DAY: f64 = 20_000.0;
pub const GROWTH_SPIKE_MIN_GB_PER_DAY: f64 = 5.0;

/// Detect a spike in the latest interval. `intervals` is
/// the window's interval count: fewer than two intervals
/// means there is no prior interval to rate a baseline
/// from, so no spike is reported — a spike is defined
/// against a recent rate, and an undefined baseline is
/// never invented.
pub fn detect_growth_spike(latest_files: f64, latest_gb: f64, baseline_files: f64, baseline_gb: f64, intervals: usize) -> Option<GrowthSpike> {
    if intervals < 2 {
        return None;
    }
    let lens = |latest: f64, baseline: f64, floor: f64| -> Option<f64> {
        if latest < floor {
            return None;
        }
        if baseline > 0.0 && latest < GROWTH_SPIKE_MULTIPLE * baseline {
            return None;
        }
        Some(if baseline > 0.0 { latest / baseline } else { 0.0 })
    };
    let f = lens(latest_files, baseline_files, GROWTH_SPIKE_MIN_FILES_PER_DAY);
    let b = lens(latest_gb, baseline_gb, GROWTH_SPIKE_MIN_GB_PER_DAY);
    if f.is_none() && b.is_none() {
        return None;
    }
    Some(GrowthSpike {
        latest_files_per_day: latest_files,
        latest_gb_per_day: latest_gb,
        baseline_files_per_day: baseline_files,
        baseline_gb_per_day: baseline_gb,
        multiple: f.unwrap_or(0.0).max(b.unwrap_or(0.0)),
        files: f.is_some(),
        bytes: b.is_some(),
    })
}

/// The plan's growth-spike line (v1.9.7): the spike, its
/// size, and its multiple — or, when the forecast ran,
/// the statement that the latest interval stayed inside
/// the recent rate envelope. An unavailable forecast
/// says so; nothing is invented either way.
pub fn growth_spike_line(f: &Forecast) -> String {
    if !f.available {
        return "unavailable: disk-watch history missing or single-row".to_string();
    }
    match &f.growth_spike {
        None => "none: the latest interval is within the recent rate envelope (no lens at 2.5x its baseline over its floor)".to_string(),
        Some(sp) => {
            let mut lenses: Vec<&str> = Vec::new();
            if sp.files { lenses.push("files"); }
            if sp.bytes { lenses.push("bytes"); }
            let mult = if sp.multiple > 0.0 {
                format!("{:.1}x the recent rate", sp.multiple)
            } else {
                "from a flat or falling recent rate".to_string()
            };
            format!(
                "GROWTH SPIKE ({}): latest interval {:+.0} files/day and {:+.2} GB/day against recent medians {:+.0} files/day and {:+.2} GB/day \u{2014} {}; the crossing projections still rate the median, not the spike",
                lenses.join("+"), sp.latest_files_per_day, sp.latest_gb_per_day, sp.baseline_files_per_day, sp.baseline_gb_per_day, mult
            )
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    pub available: bool,
    pub files_per_day: f64,
    pub gb_per_day: f64,
    pub span_days: f64,
    /// How many per-interval rates the reported rates are the
    /// median of (v1.2.1): 1 means the single-interval rate, the
    /// pre-v1.2.1 behavior, kept for a two-observation history.
    pub intervals: usize,
    pub nearest_label: String,
    pub nearest_days: Option<f64>,
    /// The nearest RED crossing across the same lenses
    /// (v1.9.2): the second escalation reads this, never the
    /// overall nearest — an AMBER crossing nearer than the
    /// RED one must not mask how close RED is.
    pub nearest_red_label: String,
    pub nearest_red_days: Option<f64>,
    pub file_amber_days: Option<f64>,
    pub byte_amber_days: Option<f64>,
    /// v1.9.7: a one-interval growth spike in the latest
    /// interval, rated against the prior intervals'
    /// median (see GrowthSpike); None when the latest
    /// interval stayed inside the recent rate envelope,
    /// or when the history holds too few intervals to
    /// define a baseline.
    pub growth_spike: Option<GrowthSpike>,
}

impl Forecast {
    pub fn unavailable() -> Forecast {
        Forecast {
            available: false,
            files_per_day: 0.0,
            gb_per_day: 0.0,
            span_days: 0.0,
            intervals: 0,
            nearest_label: "none".to_string(),
            nearest_days: None,
            nearest_red_label: "none".to_string(),
            nearest_red_days: None,
            file_amber_days: None,
            byte_amber_days: None,
            growth_spike: None,
        }
    }
}

/// How far ahead a crossing projection is reported, in days. A
/// linear rate read off the last interval is a short-horizon
/// instrument: a crossing farther out than this will be
/// re-projected hundreds of times before it can matter, and
/// naming a day count for it lends it a precision it does not
/// have. Crossings beyond the horizon are reported as no
/// crossing.
pub const FORECAST_HORIZON_DAYS: f64 = 365.0;

/// How many of the most recent intervals the forecast rates
/// (v1.2.1). The window bounds the median's memory: older
/// intervals fall out instead of anchoring the rate forever,
/// and a history shorter than the window simply contributes
/// every interval it has.
pub const FORECAST_WINDOW_INTERVALS: usize = 7;

/// The median of a set of per-interval rates: the middle rate
/// (the mean of the two middle rates for an even count). A
/// single-interval spike or stall moves the median not at all
/// until it is half the window — that is the point (v1.2.1).
fn median(rates: &mut [f64]) -> f64 {
    if rates.is_empty() {
        return 0.0;
    }
    rates.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let n = rates.len();
    if n % 2 == 1 {
        rates[n / 2]
    } else {
        (rates[n / 2 - 1] + rates[n / 2]) / 2.0
    }
}

/// The forecast computation (v2.3 semantics, re-based on the
/// gate's lenses in v1.0.3; rates re-based on the median
/// interval in v1.2.1): rate growth from the history — the
/// median of the per-interval rates over the most recent
/// FORECAST_WINDOW_INTERVALS intervals, falling back to the
/// single interval when the history holds only two observations
/// — then project days to the crossings of the
/// SAME thresholds evaluate_gate reads — the volume lens's free
/// fractions of this volume's total, the quota lens's ceilings
/// (only when the node has that lens on), and the file lens's
/// configured counts. Until v1.0.3 the byte half projected the
/// legacy absolute levels (95/102 GB) whatever the node's
/// configuration, so the forecast contradicted the gate it
/// forecasts on every ranch volume.
///
/// A crossing the current reading has already reached is the
/// gate's verdict, not a forecast: projecting it would report
/// 0.0 days for a level the lenses already own — exactly the
/// v1.0.2 fleet failure, where the second plan on a healthy
/// ranch node flipped to FORECAST AMBER because its volume had
/// long since passed a ceiling that no longer applies to it.
/// Flat or falling growth projects nothing, and nothing is
/// projected beyond FORECAST_HORIZON_DAYS. Fewer than two usable
/// observations degrades to unavailable — never invented.
///
/// Why the median (v1.2.1, from the 2026-11-12 evaluation of
/// 2026-11-11 and re-proven by 2026-11-12's interval): rating
/// from the last interval alone made the nearest-crossing
/// estimate whipsaw with whatever the last day happened to do —
/// file AMBER read ~1.4 days out on the 2026-11-10 interval,
/// ~14 days out on 2026-11-11's, ~9.9 days out on 2026-11-12's,
/// while the underlying series never changed character. The
/// median of the recent intervals reports the series' typical
/// rate: a planner whose warnings hold still long enough to
/// act on.
pub fn forecast_gate(history: &[DiskObs], cfg: &GateConfig, total_bytes: Option<u64>) -> Forecast {
    if history.len() < 2 {
        return Forecast::unavailable();
    }
    let b = &history[history.len() - 1];
    let start = history.len().saturating_sub(FORECAST_WINDOW_INTERVALS + 1);
    let window = &history[start..];
    let mut gb_rates: Vec<f64> = Vec::new();
    let mut fc_rates: Vec<f64> = Vec::new();
    for pair in window.windows(2) {
        let ispan = (pair[1].day - pair[0].day).max(1) as f64;
        gb_rates.push((pair[1].used_gb - pair[0].used_gb) / ispan);
        fc_rates.push((pair[1].files as f64 - pair[0].files as f64) / ispan);
    }
    // v1.9.7: the latest interval's rates and the baseline
    // (the median of the prior intervals in the window),
    // captured before the medians below consume the rate
    // vectors. With fewer than two intervals there is no
    // baseline and the detector reports no spike.
    let latest_fc = fc_rates.last().copied().unwrap_or(0.0);
    let latest_gb = gb_rates.last().copied().unwrap_or(0.0);
    let baseline_fc = if fc_rates.len() > 1 { median(&mut fc_rates[..fc_rates.len() - 1].to_vec()) } else { 0.0 };
    let baseline_gb = if gb_rates.len() > 1 { median(&mut gb_rates[..gb_rates.len() - 1].to_vec()) } else { 0.0 };
    let growth_spike = detect_growth_spike(latest_fc, latest_gb, baseline_fc, baseline_gb, gb_rates.len());
    let intervals = gb_rates.len();
    let gb_rate = median(&mut gb_rates);
    let fc_rate = median(&mut fc_rates);
    let span = (b.day - window[0].day).max(1) as f64;
    let days_to = |target: f64, cur: f64, rate: f64| -> Option<f64> {
        if cur >= target || rate <= 0.0 {
            None
        } else {
            let d = (target - cur) / rate;
            if d <= FORECAST_HORIZON_DAYS { Some(d) } else { None }
        }
    };
    // v1.9.2: RED crossings are tracked in their own list as
    // they are built, so the second escalation can read the
    // nearest RED specifically. A RED level already reached
    // yields None from days_to, exactly as for the overall
    // nearest — it is the gate's verdict, not a forecast.
    let file_red = (
        format!("file RED ({})", fmt_count(cfg.file_red)),
        days_to(cfg.file_red as f64, b.files as f64, fc_rate),
    );
    let mut red_cands: Vec<(String, Option<f64>)> = vec![file_red.clone()];
    let mut cands: Vec<(String, Option<f64>)> = vec![
        (
            format!("file AMBER ({})", fmt_count(cfg.file_amber)),
            days_to(cfg.file_amber as f64, b.files as f64, fc_rate),
        ),
        file_red,
    ];
    // The nearest byte-lens AMBER crossing across the lenses that
    // are on, for the rendered summary line.
    let mut byte_amber: Option<f64> = None;
    let mut note_amber = |d: Option<f64>| {
        if let Some(d) = d {
            byte_amber = Some(byte_amber.map_or(d, |x: f64| x.min(d)));
        }
    };
    if cfg.volume_on {
        if let Some(total) = total_bytes {
            // used_gb is decimal GB (bytes / 1e9, as the probe
            // records it); the lens targets are used levels at
            // which the free fraction of THIS volume crosses the
            // configured percentages.
            let total_gb = total as f64 / 1.0e9;
            let amber_used = total_gb * (1.0 - cfg.free_amber_pct / 100.0);
            let red_used = total_gb * (1.0 - cfg.free_red_pct / 100.0);
            let da = days_to(amber_used, b.used_gb, gb_rate);
            note_amber(da);
            cands.push((format!("volume AMBER ({:.0}% free)", cfg.free_amber_pct), da));
            let volume_red = (
                format!("volume RED ({:.0}% free)", cfg.free_red_pct),
                days_to(red_used, b.used_gb, gb_rate),
            );
            red_cands.push(volume_red.clone());
            cands.push(volume_red);
        }
    }
    if cfg.quota_on {
        let da = days_to(cfg.quota_amber_gb, b.used_gb, gb_rate);
        note_amber(da);
        cands.push((format!("quota AMBER ({:.0} GB)", cfg.quota_amber_gb), da));
        let quota_red = (
            format!("quota RED ({:.0} GB)", cfg.quota_red_gb),
            days_to(cfg.quota_red_gb, b.used_gb, gb_rate),
        );
        red_cands.push(quota_red.clone());
        cands.push(quota_red);
    }
    let file_amber_days = cands[0].1;
    let (near_label, near_days) = cands
        .into_iter()
        .fold(("none".to_string(), None), |acc, c| match (acc.1, c.1) {
            (None, Some(_)) => (c.0, c.1),
            (Some(a), Some(d)) if d < a => (c.0, c.1),
            _ => acc,
        });
    let (near_red_label, near_red_days) = red_cands
        .into_iter()
        .fold(("none".to_string(), None), |acc, c| match (acc.1, c.1) {
            (None, Some(_)) => (c.0, c.1),
            (Some(a), Some(d)) if d < a => (c.0, c.1),
            _ => acc,
        });
    let round2 = |d: f64| (d * 100.0).round() / 100.0;
    Forecast {
        available: true,
        files_per_day: fc_rate.round(),
        gb_per_day: round2(gb_rate),
        span_days: span,
        intervals,
        nearest_label: near_label,
        nearest_days: near_days.map(round2),
        nearest_red_label: near_red_label,
        nearest_red_days: near_red_days.map(round2),
        file_amber_days: file_amber_days.map(round2),
        byte_amber_days: byte_amber.map(round2),
        growth_spike,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanRow {
    pub coordinate: String,
    pub title: String,
    pub class: Class,
    pub execution: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanData {
    pub disk_date: String,
    pub used_gb: f64,
    pub disk_level: String,
    pub files: u64,
    /// The measured volume (root + bytes), for rendering: the
    /// plan names the volume it judged, in GiB.
    pub vol_root: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    /// The root the file count was taken under, named in the plan.
    pub files_root: String,
    pub byte_gate: String,
    pub file_gate: String,
    /// Which lens fired and the numbers it fired on.
    pub gate_reason: String,
    pub byte_detail: String,
    pub file_detail: String,
    pub disk_gate: String,
    pub disk_gate_action: String,
    pub forecast: Forecast,
    /// v1.9.4: at RED (the gate's own or FORECAST RED), the
    /// move that goes with the colour — top consumers from
    /// the disk state flagged as offload candidates, or the
    /// gate-derived fallback when the state names none.
    /// Empty at every other gate state.
    pub red_remediation: Vec<String>,
    /// v1.9.5: SHA-256 fingerprint of the plan's inputs
    /// (task rows in order + current disk observation +
    /// history series). A consumer re-checking an unchanged
    /// world compares one hash instead of re-verifying
    /// every input — the tick herd's exit (nightly
    /// evaluations 2026-12-04/05/06). Host snapshots are
    /// deliberately excluded: they move every run.
    pub input_fingerprint: String,
    /// v1.9.6: the cached hub-health verdict line (see
    /// hub_health_line) \u{2014} the verdict, its age, and the
    /// named fallback when it escalates.
    pub hub_health: String,
    /// v1.9.8: the cached egress-health verdict line (see
    /// egress_health_line) \u{2014} the verdict, its age, and
    /// the retry discipline when the path is down.
    pub egress_health: String,
    /// v1.9.9: the scheduler-load line (see
    /// scheduler_load_line) \u{2014} the census, its age, and
    /// the gate's word, with its named action at AMBER/RED.
    pub scheduler_load: String,
    /// v1.9.10: the bounded-capture verdict line (see
    /// capture_verdict_line) — the tag, its verdict,
    /// and its age against the 1,800 s bound.
    pub capture_verdict: String,
    /// v1.9.11: the cached bars verdict line (see
    /// bars_verdict_line) — the candidate, its verdict,
    /// the leg it turns on, and the diagnosis it names.
    pub bars_verdict: String,
    /// v1.9.7: the growth-spike line (see
    /// growth_spike_line) \u{2014} the spike, its size, and
    /// its multiple, or the no-spike statement.
    pub growth_spike: String,
    pub ram_available_mb: f64,
    pub load1: f64,
    pub counts: (usize, usize, usize), // video, build, light
    pub rows: Vec<PlanRow>,
    /// Fair draw receipt (v1.7.3): the seed the plan drew
    /// from, the eligible roster it drew over, and the node
    /// picked for each placed heavy row, in row order. An
    /// empty roster means no picks — heavy rows QUEUED.
    pub draw_seed: u64,
    pub roster: Vec<String>,
    pub draw_picks: Vec<String>,
}

impl PlanData {
    pub fn open_tasks(&self) -> usize {
        self.rows.len()
    }
}

/// splitmix64 — the fair draw's stream (v1.7.3). Small,
/// exact, dependency-free; a plan's picks are reproducible
/// from its receipted seed, which is what makes the draw
/// auditable rather than a claim.
fn draw_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Parse the config record's `ranch_roster` value (v1.7.3):
/// comma-separated node names, whitespace-trimmed, empties
/// and duplicates dropped, order preserved (order carries
/// no preference — the draw is uniform over the roster —
/// it is kept only so the receipt reads as configured).
pub fn parse_roster(v: Option<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(v) = v {
        for part in v.split(',') {
            let name = part.trim().to_string();
            if !name.is_empty() && !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// Compute the plan:
/// - byte gate: the worse of the lenses that are ON (see
///   evaluate_gate) — the volume lens judges the measured volume's
///   free fraction; the quota lens, only where a node configures
///   it, reproduces the old absolute ceiling (AMBER 95 GB / RED
///   102 GB, thresholds anchored to the 2026-11-08 EDQUOT failure
///   at ~106 GB on the Muse VM's staging quota — a real ceiling
///   on that one machine, a false verdict everywhere else).
/// - file gate (v2.2): AMBER/RED at the configured counts under
///   the named staging root — the count is the faster-moving half
///   of the disk currency, and a byte-only gate can sit GREEN
///   while the count runs at the wall.
/// - disk gate = the worse of the two halves.
/// - forecast gate (v2.3, re-based on the lenses in v1.0.3): a
///   GREEN disk gate escalates to AMBER when the nearest crossing
///   projected under the node's configured lenses is within 3
///   days. A planner that only watches crossings gives no lead
///   time — and a forecast that projects levels the gate no
///   longer reads gives false alarms instead. From v1.9.2 the
///   forecast also learns the second escalation: an AMBER disk
///   gate escalates to RED when the nearest RED crossing is
///   within 3 days — an AMBER gate days from RED is a HOLD
///   that has not been said yet. From v1.9.3 the escalations
///   render a sub-day horizon in hours (see fmt_horizon):
///   at 0.1 days the margin that matters is ~2 hours, and
///   "{:.1} days" rounds it out of the sentence.
pub fn compute(tasks: &[TaskInput], current: &DiskObs, history: &[DiskObs], host: (f64, f64), gate: &GateInputs) -> PlanData {
    let eval = evaluate_gate(current, gate.volume.as_ref(), &gate.files_root, &gate.config);
    let byte_gate = eval.byte_gate.as_str();
    let file_gate = eval.file_gate.as_str();
    let mut disk_gate = eval.disk_gate.as_str();
    let mut disk_gate_action: String = eval.action.clone();
    let forecast = forecast_gate(history, &gate.config, gate.volume.as_ref().map(|v| v.total_bytes));
    if let Some(near_days) = forecast.nearest_days {
        if near_days <= 3.0 && disk_gate == "GREEN" {
            disk_gate = "AMBER";
            disk_gate_action = format!(
                "FORECAST AMBER — {} projected in {} at the last interval's growth rate; no new staging, heavy execution ranch-only, move staging before the crossing",
                forecast.nearest_label, fmt_horizon(near_days)
            );
        }
    }
    // v1.9.2: the second escalation. An AMBER gate (the lens's
    // own, or the first escalation's) whose nearest RED
    // crossing is inside the same 3-day window escalates to
    // RED — the state whose enforcement already exists below
    // (heavy rows HELD), now reachable by projection too.
    if let Some(red_days) = forecast.nearest_red_days {
        if red_days <= 3.0 && disk_gate == "AMBER" {
            disk_gate = "RED";
            disk_gate_action = format!(
                "FORECAST RED — {} projected in {} at the last interval's growth rate; HOLD all new heavy placements, move staging before the crossing",
                forecast.nearest_red_label, fmt_horizon(red_days)
            );
        }
    }

    // v1.9.4: a RED gate carries its move. The 2026-12-02
    // evaluation: the forecast said file-RED was hours away,
    // the plan emitted a colour, and the day crossed RED
    // (+18,611 files to 1,316,389) with no offload planned.
    let mut red_remediation: Vec<String> = Vec::new();
    if disk_gate == "RED" {
        let mut top = current.top.clone();
        top.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        for (name, gb) in top.iter().take(5) {
            red_remediation.push(format!(
                "offload candidate: {} ({:.2} GB) — move off {} to ranch storage before any new staging",
                name, gb, gate.files_root
            ));
        }
        if red_remediation.is_empty() {
            red_remediation.push(format!(
                "no consumer list in the disk state — prune or consolidate file-heavy trees under {} and move staging to ranch storage before any new staging",
                gate.files_root
            ));
        }
    }

    let (mut nv, mut nb, mut nl) = (0usize, 0usize, 0usize);
    let mut rows: Vec<PlanRow> = Vec::new();
    let mut draw_state = gate.draw_seed;
    let mut draw_picks: Vec<String> = Vec::new();
    for t in tasks {
        let class = classify(&t.title, &t.request);
        match class {
            Class::Video => nv += 1,
            Class::Build => nb += 1,
            Class::Light => nl += 1,
        }
        let execution = if disk_gate == "RED" && class != Class::Light {
            "HELD (disk gate RED)".to_string()
        } else if disk_gate == "AMBER" && class == Class::Light {
            "vm:light-coordination (no staging)".to_string()
        } else if class == Class::Light {
            "vm:light-coordination".to_string()
        } else if gate.roster.is_empty() {
            // The ruling's named outcome: no eligible node is a
            // QUEUED placement, never a silent hub fallback.
            "ranch:QUEUED (fair draw — roster empty, no eligible node)".to_string()
        } else {
            let pick = gate.roster[(draw_next(&mut draw_state) % gate.roster.len() as u64) as usize].clone();
            draw_picks.push(pick.clone());
            match class {
                Class::Video => format!("ranch:{} (video — never on VM)", pick),
                _ => format!("ranch:{}", pick),
            }
        };
        rows.push(PlanRow {
            coordinate: t.coordinate.clone(),
            title: t.title.clone(),
            class,
            execution,
        });
    }

    // v1.9.5: fingerprint the inputs. Canonical form: one
    // line per task (unit-separated fields), then the
    // current observation, its top consumers, and the
    // history series. Same inputs -> same fingerprint,
    // by construction; any input change moves it.
    let mut fp_src = String::new();
    for t in tasks {
        fp_src.push_str(&t.coordinate);
        fp_src.push('\u{1f}');
        fp_src.push_str(&t.title);
        fp_src.push('\u{1f}');
        fp_src.push_str(&t.request);
        fp_src.push('\n');
    }
    fp_src.push_str(&format!("disk:{}:{}:{}:{}\n", current.day, current.used_gb, current.files, current.level));
    for (name, gb) in &current.top {
        fp_src.push_str(&format!("top:{}={}\n", name, gb));
    }
    for h in history {
        fp_src.push_str(&format!("hist:{}:{}:{}\n", h.day, h.used_gb, h.files));
    }
    let input_fingerprint = crate::hash::hex(&crate::hash::sha256(fp_src.as_bytes()));
    let hub_health = hub_health_line(gate.hub_health.as_ref(), current.day);
    let egress_health = egress_health_line(gate.egress_health.as_ref(), current.day);
    let scheduler_load = scheduler_load_line(gate.scheduler_load.as_ref(), &gate.config, current.day);
    let capture_verdict = capture_verdict_line(gate.capture_verdict.as_ref());
    let bars_verdict = bars_verdict_line(gate.bars_verdict.as_ref(), current.day);
    let growth_spike = growth_spike_line(&forecast);

    PlanData {
        disk_date: String::new(), // caller stamps the reading's date text
        used_gb: current.used_gb,
        disk_level: current.level.clone(),
        files: current.files,
        vol_root: gate.volume.as_ref().map(|v| v.root.clone()).unwrap_or_default(),
        total_bytes: gate.volume.as_ref().map(|v| v.total_bytes).unwrap_or(0),
        used_bytes: gate.volume.as_ref().map(|v| v.used_bytes).unwrap_or(0),
        free_bytes: gate.volume.as_ref().map(|v| v.free_bytes).unwrap_or(0),
        files_root: gate.files_root.clone(),
        byte_gate: byte_gate.to_string(),
        file_gate: file_gate.to_string(),
        gate_reason: eval.reason.clone(),
        byte_detail: eval.byte_detail.clone(),
        file_detail: eval.file_detail.clone(),
        disk_gate: disk_gate.to_string(),
        disk_gate_action,
        forecast,
        red_remediation,
        input_fingerprint,
        hub_health,
        egress_health,
        scheduler_load,
        capture_verdict,
        bars_verdict,
        growth_spike,
        ram_available_mb: host.0,
        load1: host.1,
        counts: (nv, nb, nl),
        rows,
        draw_seed: gate.draw_seed,
        roster: gate.roster.clone(),
        draw_picks,
    }
}

/// Days from civil date (Howard Hinnant's algorithm) — the v2.3
/// date arithmetic, carried verbatim in behavior.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let ya = if m <= 2 { y - 1 } else { y };
    let era = if ya >= 0 { ya } else { ya - 399 } / 400;
    let yoe = ya - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Render a projected crossing horizon (v1.9.3): under a day,
/// a fractional-day figure hides the margin that matters —
/// 0.1 days is ~2 hours, and a HOLD decision reads differently
/// at hours than at "0.1 days". Sub-day horizons render in
/// whole hours (rounded, minimum 1); a day or more keeps the
/// day figure the older lines used.
pub fn fmt_horizon(days: f64) -> String {
    if days < 1.0 {
        let hours = (days * 24.0).round().max(1.0) as u64;
        format!("~{} hour{}", hours, if hours == 1 { "" } else { "s" })
    } else {
        format!("{:.1} days", days)
    }
}

fn forecast_line(plan: &PlanData) -> String {
    let f = &plan.forecast;
    if !f.available {
        return "forecast unavailable: disk-watch history missing or single-row".to_string();
    }
    let fmt_days = |v: Option<f64>| -> String {
        match v {
            Some(d) if d < 1.0 => format!("~{} h", (d * 24.0).round().max(1.0) as u64),
            Some(d) => format!("{:.1} d", d),
            None => "never at this rate".to_string(),
        }
    };
    let basis = if f.intervals <= 1 {
        format!("last interval, {} d", f.span_days as i64)
    } else {
        format!("median of {} intervals, {} d", f.intervals, f.span_days as i64)
    };
    let mut line = format!(
        "growth {:+.0} files/day, {:+.2} GB/day ({}) \u{2014} nearest crossing: {} in {}; file AMBER {}, byte AMBER {}",
        f.files_per_day,
        f.gb_per_day,
        basis,
        f.nearest_label,
        fmt_days(f.nearest_days),
        fmt_days(f.file_amber_days),
        fmt_days(f.byte_amber_days)
    );
    if let Some(sp) = &f.growth_spike {
        let mult = if sp.multiple > 0.0 {
            format!("{:.1}x the recent rate", sp.multiple)
        } else {
            "from a flat or falling recent rate".to_string()
        };
        line.push_str(&format!(
            " \u{2014} GROWTH SPIKE: latest interval {:+.0} files/day, {:+.2} GB/day ({})",
            sp.latest_files_per_day, sp.latest_gb_per_day, mult
        ));
    }
    line
}

/// Human-readable rendering of a plan (the v1 shape, kept). In the
/// scratch line this renders from PlanData; the same text is what a
/// plan record stores as its rendered scroll.
pub fn render(plan: &PlanData) -> String {
    let mut out = String::new();
    out.push_str("qexo — placement plan\n");
    out.push_str("four currencies, at a glance:\n");
    if plan.total_bytes > 0 {
        out.push_str(&format!(
            "  disk:      {} used of {} ({} free) on the volume at {}, {} files\n",
            fmt_gib(plan.used_bytes),
            fmt_gib(plan.total_bytes),
            fmt_gib(plan.free_bytes),
            plan.vol_root,
            plan.files
        ));
    } else {
        out.push_str(&format!(
            "  disk:      {:.2} GB used ({}), {} files — no volume reading available\n",
            plan.used_gb, plan.disk_level, plan.files
        ));
    }
    out.push_str(&format!(
        "  disk gate: {} — {}\n",
        plan.disk_gate, plan.disk_gate_action
    ));
    out.push_str(&format!(
        "  file gate: {} — {}\n",
        plan.file_gate, plan.file_detail
    ));
    out.push_str(&format!("  forecast:  {}\n", forecast_line(plan)));
    out.push_str(&format!("  input fingerprint: {}\n", plan.input_fingerprint));
    out.push_str(&format!("  hub health: {}\n", plan.hub_health));
    out.push_str(&format!("  egress health: {}\n", plan.egress_health));
    out.push_str(&format!("  scheduler load: {}\n", plan.scheduler_load));
    out.push_str(&format!("  capture verdict: {}\n", plan.capture_verdict));
    out.push_str(&format!("  bars verdict: {}\n", plan.bars_verdict));
    out.push_str(&format!("  growth spike: {}\n", plan.growth_spike));
    if !plan.red_remediation.is_empty() {
        out.push_str(&format!("  red remediation: {}\n", plan.red_remediation.join("; ")));
    }
    out.push_str(&format!(
        "  cpu/ram:   host snapshot — {:.0} MB RAM available, load {:.2}\n",
        plan.ram_available_mb, plan.load1
    ));
    out.push_str(&format!("  inference: Emise carries all {} open tasks\n", plan.open_tasks()));
    if plan.roster.is_empty() {
        out.push_str("  fair draw: roster empty — heavy placements QUEUED, no silent hub fallback\n");
    } else {
        out.push_str(&format!(
            "  fair draw: seed {} over roster [{}] — no node holds a default\n",
            plan.draw_seed,
            plan.roster.join(", ")
        ));
    }
    out.push_str("\nplacements (inference → Emise for every task):\n");
    if plan.disk_gate == "RED" {
        out.push_str("  ** DISK GATE RED: every heavy placement below is HELD — do not dispatch until the gate clears. **\n");
    }
    for r in &plan.rows {
        let title: String = r.title.chars().take(78).collect();
        out.push_str(&format!(
            "  [{}] {} — inference: Emise · exec: {} · class: {}\n",
            r.coordinate,
            title,
            r.execution,
            r.class.name()
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(day: i64, used_gb: f64, level: &str, files: u64) -> DiskObs {
        DiskObs { day, used_gb, level: level.to_string(), files, top: Vec::new() }
    }
    fn task(coord: &str, title: &str) -> TaskInput {
        TaskInput { coordinate: coord.into(), title: title.into(), request: String::new() }
    }
    /// Default gate inputs: the from-scratch defaults — volume
    /// lens only (no volume supplied in most unit fixtures), file
    /// lens at the standard counts.
    fn gin() -> GateInputs {
        GateInputs { volume: None, files_root: "/staging".to_string(), config: GateConfig::default(), roster: vec!["aletheia-core".to_string(), "rock-mountain".to_string(), "scroll-central".to_string()], draw_seed: 42, hub_health: None, egress_health: None, scheduler_load: None, capture_verdict: None, bars_verdict: None }
    }
    /// The old world's configuration: the quota lens on at the
    /// VM's 95/102 GB ceiling. Every pre-v1.0.2 gate expectation is
    /// expressed through this — the old behavior, now by config.
    fn gin_quota() -> GateInputs {
        let mut config = GateConfig::default();
        config.quota_on = true;
        GateInputs { volume: None, files_root: "/staging".to_string(), config, roster: vec!["aletheia-core".to_string(), "rock-mountain".to_string(), "scroll-central".to_string()], draw_seed: 42, hub_health: None, egress_health: None, scheduler_load: None, capture_verdict: None, bars_verdict: None }
    }
    fn vol(root: &str, total: u64, used: u64, free: u64) -> Volume {
        Volume { root: root.to_string(), total_bytes: total, used_bytes: used, free_bytes: free }
    }

    #[test]
    fn classify_precedence() {
        assert_eq!(classify("V16 film render", ""), Class::Video);
        assert_eq!(classify("cargo build the thing", ""), Class::Build);
        assert_eq!(classify("write a note", ""), Class::Light);
    }

    #[test]
    fn disk_gate_states() {
        // Ported from the old line's gate battery: same readings,
        // same outcomes, values instead of file text — expressed
        // through the quota lens (gin_quota), which is what the old
        // absolute thresholds now are. One old case is retired with
        // its mechanism: an external watcher's level word forcing
        // RED. The telemetry series is qexo's own now; the level
        // recorded with an observation is this gate's own output,
        // not an input, so there is no watcher word to honor.
        let tasks = vec![task("1.1.1/1.1.1/1.1.1", "film encode"), task("2.2.2/2.2.2/2.2.2", "think")];
        let gate = |o: DiskObs| compute(&tasks, &o, &[], (0.0, 0.0), &gin_quota());
        let p = gate(obs(1, 71.0, "GREEN", 1));
        assert_eq!(p.disk_gate, "GREEN");
        // v1.7.3: the video placement is a roster draw now, not
        // the old hub default — membership + suffix, not a name.
        assert!(p.rows[0].execution.starts_with("ranch:"), "{}", p.rows[0].execution);
        assert!(p.rows[0].execution.ends_with("(video — never on VM)"), "{}", p.rows[0].execution);
        assert!(["aletheia-core", "rock-mountain", "scroll-central"].iter().any(|n| p.rows[0].execution.contains(n)), "{}", p.rows[0].execution);
        assert_eq!(p.rows[1].execution, "vm:light-coordination");
        let p = gate(obs(1, 96.0, "GREEN", 1));
        assert_eq!(p.disk_gate, "AMBER");
        assert_eq!(p.rows[1].execution, "vm:light-coordination (no staging)");
        let p = gate(obs(1, 103.0, "GREEN", 1));
        assert_eq!(p.disk_gate, "RED");
        assert_eq!(p.rows[0].execution, "HELD (disk gate RED)");
        assert_eq!(p.rows[1].execution, "vm:light-coordination");
        let p = gate(obs(1, 71.0, "GREEN", 1_150_000));
        assert_eq!(p.disk_gate, "AMBER");
        assert_eq!(p.file_gate, "AMBER");
        let p = gate(obs(1, 71.0, "GREEN", 1_310_000));
        assert_eq!(p.disk_gate, "RED");
        assert_eq!(p.rows[0].execution, "HELD (disk gate RED)");
        let p = gate(obs(1, 71.0, "GREEN", 1_099_999));
        assert_eq!(p.disk_gate, "GREEN");
    }

    #[test]
    fn file_gate_action_speaks_file() {
        // 2026-11-27's shape: bytes calm, files past AMBER at
        // 1,220,773. The action must direct file-count
        // remediation, not byte staging language alone (v1.9.1).
        let o = obs(1, 80.34, "AMBER", 1_220_773);
        let e = evaluate_gate(&o, None, "/home", &GateConfig::default());
        assert_eq!(e.file_gate, "AMBER");
        assert_eq!(e.disk_gate, "AMBER");
        assert!(e.action.contains("file count is the binding half"), "action: {}", e.action);
        assert!(e.action.contains("prune or consolidate file-heavy trees"), "action: {}", e.action);
        // File RED: the HOLD names the file half too.
        let o = obs(1, 71.0, "GREEN", 1_310_000);
        let e = evaluate_gate(&o, None, "/home", &GateConfig::default());
        assert_eq!(e.disk_gate, "RED");
        assert!(e.action.contains("file count is the binding half"), "action: {}", e.action);
        // Byte AMBER (volume lens, 15% free): legacy wording,
        // no file-remediation language.
        let gib = 1_073_741_824u64;
        let v = vol("/data", 100 * gib, 85 * gib, 15 * gib);
        let o = obs(1, 85.0, "GREEN", 10);
        let e = evaluate_gate(&o, Some(&v), "/data", &GateConfig::default());
        assert_eq!(e.byte_gate, "AMBER");
        assert_eq!(e.disk_gate, "AMBER");
        assert!(e.action.contains("no new staging under /data"), "action: {}", e.action);
        assert!(!e.action.contains("binding half"), "action: {}", e.action);
    }

    #[test]
    fn red_remediation_names_top_consumers() {
        // The 2026-12-02 crossing: files 1,316,389 (past RED),
        // top consumers goals 24.09 GB / cac-dist 13.47 GB.
        let mut o = obs(1, 91.05, "GREEN", 1_316_389);
        o.top = vec![("cac-dist".to_string(), 13.47), ("goals".to_string(), 24.09)];
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &o, &[], (0.0, 0.0), &gin());
        assert_eq!(p.disk_gate, "RED");
        assert_eq!(p.red_remediation.len(), 2);
        assert!(p.red_remediation[0].contains("goals"), "largest first: {:?}", p.red_remediation);
        assert!(p.red_remediation[0].contains("offload candidate"), "{:?}", p.red_remediation);
        let out = render(&p);
        assert!(out.contains("red remediation:"), "render:\n{}", out);
        assert!(out.contains("cac-dist"), "render:\n{}", out);
    }

    #[test]
    fn red_remediation_no_invented_consumers() {
        // RED with no consumer list in the state: one fallback
        // move, naming no consumer that was not recorded.
        let o = obs(1, 71.0, "GREEN", 1_310_000);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &o, &[], (0.0, 0.0), &gin());
        assert_eq!(p.disk_gate, "RED");
        assert_eq!(p.red_remediation.len(), 1);
        assert!(p.red_remediation[0].contains("no consumer list"), "{:?}", p.red_remediation);
        // And a GREEN plan carries no remediation at all.
        let o = obs(1, 71.0, "GREEN", 10);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &o, &[], (0.0, 0.0), &gin());
        assert_eq!(p.disk_gate, "GREEN");
        assert!(p.red_remediation.is_empty());
        assert!(!render(&p).contains("red remediation"));
    }

    #[test]
    fn input_fingerprint_stable_and_sensitive() {
        // v1.9.5: identical inputs -> identical fingerprint
        // (a tick can diff instead of re-verify); any input
        // change — a task, the disk observation — moves it.
        let o = obs(1, 71.0, "GREEN", 10);
        let tasks = [task("1.1.1/1.1.1/1.1.1", "think")];
        let p1 = compute(&tasks, &o, &[], (0.0, 0.0), &gin());
        let p2 = compute(&tasks, &o, &[], (0.0, 0.0), &gin());
        assert_eq!(p1.input_fingerprint, p2.input_fingerprint);
        assert_eq!(p1.input_fingerprint.len(), 64);
        assert!(p1.input_fingerprint.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        let changed = [task("1.1.1/1.1.1/1.1.1", "think harder")];
        let p3 = compute(&changed, &o, &[], (0.0, 0.0), &gin());
        assert_ne!(p1.input_fingerprint, p3.input_fingerprint);
        let o2 = obs(1, 71.0, "GREEN", 11);
        let p4 = compute(&tasks, &o2, &[], (0.0, 0.0), &gin());
        assert_ne!(p1.input_fingerprint, p4.input_fingerprint);
        let out = render(&p1);
        assert!(out.contains(&format!("input fingerprint: {}", p1.input_fingerprint)), "render:\n{}", out);
    }

    #[test]
    fn parse_top_consumers_pairs() {
        let v = parse_top_consumers(Some("goals=24.09, cac-dist=13.47, junk, x=".to_string()));
        assert_eq!(v, vec![("goals".to_string(), 24.09), ("cac-dist".to_string(), 13.47)]);
        assert!(parse_top_consumers(None).is_empty());
    }

    #[test]
    fn gate_ranch_volume_is_green() {
        // The aletheia-core incident (2026-11-12): 808.96 GB used
        // on a 3.6 TB volume with ~2.7 TB free read RED under the
        // VM's absolute thresholds. Through the volume lens, the
        // same numbers are what they are: a healthy volume.
        let gib = 1_073_741_824u64;
        let v = vol("/", 3_586 * gib, 754 * gib, 2_700 * gib);
        let g = GateInputs { volume: Some(v), files_root: "/var/lib/qexo".to_string(), config: GateConfig::default(), roster: vec!["aletheia-core".to_string(), "rock-mountain".to_string()], draw_seed: 42, hub_health: None, egress_health: None, scheduler_load: None, capture_verdict: None, bars_verdict: None };
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &obs(1, 808.96, "GREEN", 6), &[], (0.0, 0.0), &g);
        assert_eq!(p.byte_gate, "GREEN");
        assert_eq!(p.disk_gate, "GREEN");
        assert!(p.gate_reason.contains("volume lens"), "reason: {}", p.gate_reason);
        assert!(p.file_detail.contains("6 files under /var/lib/qexo"), "file detail: {}", p.file_detail);
        let out = render(&p);
        assert!(out.contains("754 GiB used of 3,586 GiB (2,700 GiB free)"), "disk line:\n{}", out);
    }

    #[test]
    fn gate_vm_quota_by_configuration() {
        // The VM case: quota lens on at 95/102 GB — the old world's
        // behavior, reproduced only where a node configures it.
        let gate = |used: f64| {
            let o = obs(1, used, "GREEN", 1);
            evaluate_gate(&o, None, "/staging", &gin_quota().config)
        };
        let e = gate(97.0);
        assert_eq!(e.byte_gate, "AMBER");
        assert_eq!(e.disk_gate, "AMBER");
        assert!(e.reason.contains("quota lens"), "reason: {}", e.reason);
        let e = gate(103.0);
        assert_eq!(e.byte_gate, "RED");
        assert_eq!(e.disk_gate, "RED");
        // And with the quota lens off (the default), the same
        // absolute numbers alone fire nothing.
        let o = obs(1, 103.0, "GREEN", 1);
        let e = evaluate_gate(&o, None, "/staging", &GateConfig::default());
        assert_eq!(e.disk_gate, "GREEN");
    }

    #[test]
    fn gate_dying_volume_is_red() {
        // A volume at 5% free is RED by the volume lens regardless
        // of absolute numbers: 94 GB used would have read GREEN
        // under the old absolute byte gate.
        let gib = 1_073_741_824u64;
        let v = vol("/data", 100 * gib, 94 * gib, 5 * gib);
        let o = obs(1, 94.0, "GREEN", 10);
        let e = evaluate_gate(&o, Some(&v), "/data", &GateConfig::default());
        assert_eq!(e.byte_gate, "RED");
        assert_eq!(e.disk_gate, "RED");
        assert!(e.reason.contains("volume lens: 5% free"), "reason: {}", e.reason);
        assert!(e.action.contains("stage nothing under /data"), "action: {}", e.action);
        assert!(!e.action.contains("VM"), "action must not name the VM: {}", e.action);
    }

    #[test]
    fn gate_config_from_lookup() {
        // Absent keys are the defaults; written keys win.
        let empty = GateConfig::from_lookup(|_| None);
        assert_eq!(empty, GateConfig::default());
        let rec = "kind: qexo config\nquota_lens: on\nquota_red_gb: 120\ndisk_gate_free_red_pct: 5\nfile_red: 42\n";
        let cfg = GateConfig::from_lookup(|k| {
            let prefix = format!("{}:", k);
            rec.lines().find_map(|l| l.strip_prefix(&prefix)).map(|v| v.trim().to_string())
        });
        assert!(cfg.quota_on);
        assert_eq!(cfg.quota_red_gb, 120.0);
        assert_eq!(cfg.free_red_pct, 5.0);
        assert_eq!(cfg.file_red, 42);
        assert_eq!(cfg.quota_amber_gb, 95.0); // untouched default
        assert!(cfg.volume_on); // untouched default
    }

    #[test]
    fn forecast_unavailable_without_history() {
        let p = compute(&[], &obs(1, 71.0, "GREEN", 900_000), &[], (0.0, 0.0), &gin());
        assert!(!p.forecast.available);
        assert_eq!(p.disk_gate, "GREEN");
        let one = vec![obs(1, 88.0, "GREEN", 1_000_000)];
        let p = compute(&[], &obs(1, 88.0, "GREEN", 1_000_000), &one, (0.0, 0.0), &gin());
        assert!(!p.forecast.available);
        assert_eq!(p.disk_gate, "GREEN");
    }

    #[test]
    fn forecast_escalates_green_to_amber() {
        // The v2.3 scenario (2026-11-10 evaluation): files grew
        // 958,424 -> 1,017,445 in one day (+59,021/day), putting
        // file AMBER ~1.4 days out.
        let d0 = days_from_civil(2026, 11, 9);
        let d1 = days_from_civil(2026, 11, 10);
        let hist = vec![obs(d0, 78.01, "GREEN", 958_424), obs(d1, 82.0, "GREEN", 1_017_445)];
        let cur = obs(d1, 82.0, "GREEN", 1_017_445);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &cur, &hist, (0.0, 0.0), &gin());
        assert!(p.forecast.available);
        assert_eq!(p.forecast.files_per_day, 59021.0);
        assert_eq!(p.forecast.nearest_label, "file AMBER (1,100,000)");
        let nd = p.forecast.nearest_days.unwrap();
        assert!(nd > 1.3 && nd < 1.5, "nearest_days {} should be ~1.4", nd);
        assert_eq!(p.disk_gate, "AMBER");
        assert!(p.disk_gate_action.starts_with("FORECAST AMBER"));
    }

    #[test]
    fn forecast_escalates_amber_to_forecast_red() {
        // Tonight's shape (2026-11-29 evaluation): the file gate
        // is AMBER at 1,220,773 files and file RED (1,300,000) is
        // ~1.2 days out at the last interval's rate (+66,127/day).
        // Pre-v1.9.2 the AMBER gate got no escalation; v1.9.2's
        // second escalation names it FORECAST RED.
        let hist = vec![obs(1, 80.34, "AMBER", 1_154_646), obs(2, 80.34, "AMBER", 1_220_773)];
        let cur = obs(2, 80.34, "AMBER", 1_220_773);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &cur, &hist, (0.0, 0.0), &gin());
        assert!(p.forecast.available);
        assert_eq!(p.file_gate, "AMBER");
        assert_eq!(p.forecast.nearest_red_label, "file RED (1,300,000)");
        let rd = p.forecast.nearest_red_days.unwrap();
        assert!(rd > 1.1 && rd < 1.3, "red crossing {} should be ~1.2 d", rd);
        assert_eq!(p.disk_gate, "RED");
        assert!(p.disk_gate_action.starts_with("FORECAST RED"), "action: {}", p.disk_gate_action);
        assert!(p.disk_gate_action.contains("file RED (1,300,000)"), "action: {}", p.disk_gate_action);
        // Same AMBER gate, slower growth: file RED ~7.9 days out
        // at +10,000/day — outside the 3-day window, no escalation.
        let hist = vec![obs(1, 80.34, "AMBER", 1_210_773), obs(2, 80.34, "AMBER", 1_220_773)];
        let p = compute(&[], &cur, &hist, (0.0, 0.0), &gin());
        assert_eq!(p.disk_gate, "AMBER");
        assert!(!p.disk_gate_action.contains("FORECAST RED"), "action: {}", p.disk_gate_action);
    }

    #[test]
    fn fmt_horizon_renders_sub_day_in_hours() {
        // v1.9.3: the horizon's unit follows its size. Sub-day
        // renders in whole hours (rounded, floor of 1); a day
        // or more keeps the day figure.
        assert_eq!(fmt_horizon(0.04), "~1 hour");
        assert_eq!(fmt_horizon(0.25), "~6 hours");
        assert_eq!(fmt_horizon(0.5), "~12 hours");
        assert_eq!(fmt_horizon(1.0), "1.0 days");
        assert_eq!(fmt_horizon(2.5), "2.5 days");
    }

    #[test]
    fn forecast_red_sub_day_names_hours() {
        // Tonight's shape (2026-12-01 disk-watch reading): the
        // file gate is AMBER at 1,297,778 files, file RED
        // (1,300,000) is 2,222 files away, and the last interval
        // grew +8,695 files — a ~0.26-day crossing. Pre-v1.9.3
        // the action read "projected in 0.3 days"; v1.9.3 names
        // the hours the morning actually has.
        let hist = vec![obs(1, 84.77, "AMBER", 1_289_083), obs(2, 85.79, "AMBER", 1_297_778)];
        let cur = obs(2, 85.79, "AMBER", 1_297_778);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &cur, &hist, (0.0, 0.0), &gin());
        assert!(p.forecast.available);
        let rd = p.forecast.nearest_red_days.unwrap();
        assert!(rd > 0.2 && rd < 0.3, "red crossing {} should be ~0.26 d", rd);
        assert_eq!(p.disk_gate, "RED");
        assert!(p.disk_gate_action.starts_with("FORECAST RED"), "action: {}", p.disk_gate_action);
        assert!(p.disk_gate_action.contains("~6 hours"), "action: {}", p.disk_gate_action);
        assert!(!p.disk_gate_action.contains("0.3 days"), "action: {}", p.disk_gate_action);
        let out = render(&p);
        assert!(out.contains("~6 h"), "render:\n{}", out);
    }

    #[test]
    fn forecast_does_not_touch_red_or_slow_growth() {
        // The RED case is the quota lens's (gin_quota): the
        // forecast must not de-escalate a gate a lens has fired.
        let hist = vec![obs(1, 70.0, "GREEN", 800_000), obs(2, 70.5, "GREEN", 801_000)];
        let p = compute(&[], &obs(2, 70.5, "GREEN", 801_000), &hist, (0.0, 0.0), &gin_quota());
        assert_eq!(p.disk_gate, "GREEN");
        let p = compute(&[], &obs(2, 103.0, "GREEN", 801_000), &hist, (0.0, 0.0), &gin_quota());
        assert_eq!(p.disk_gate, "RED");
        let hist = vec![obs(1, 80.0, "GREEN", 900_000), obs(2, 79.0, "GREEN", 890_000)];
        let p = compute(&[], &obs(2, 79.0, "GREEN", 890_000), &hist, (0.0, 0.0), &gin_quota());
        assert!(p.forecast.available);
        assert_eq!(p.forecast.nearest_days, None);
    }

    #[test]
    fn forecast_ranch_volume_projects_no_crossing() {
        // The fleet regression (2026-11-12 rollout): a ranch
        // volume at ~809 GB used (754 GiB of 3,586 GiB, ~74%
        // free) growing +0.06 GB/day. Under the legacy levels the
        // second plan flipped to "FORECAST AMBER — byte AMBER
        // (95 GB) projected in 0.0 days" because the volume had
        // long since passed 95 GB — a ceiling its gate no longer
        // reads. Under the node's own lenses there is no crossing
        // to project: the volume AMBER level sits ~2,900 GB away,
        // tens of thousands of days out at this rate — beyond the
        // horizon, so no crossing at all.
        let gib = 1_073_741_824u64;
        let v = vol("/", 3_586 * gib, 754 * gib, 2_700 * gib);
        let g = GateInputs { volume: Some(v), files_root: "/var/lib/qexo".to_string(), config: GateConfig::default(), roster: vec!["aletheia-core".to_string(), "rock-mountain".to_string()], draw_seed: 42, hub_health: None, egress_health: None, scheduler_load: None, capture_verdict: None, bars_verdict: None };
        let hist = vec![obs(1, 809.07, "GREEN", 6), obs(2, 809.13, "GREEN", 6)];
        let cur = obs(2, 809.13, "GREEN", 6);
        let p = compute(&[task("1.1.1/1.1.1/1.1.1", "think")], &cur, &hist, (0.0, 0.0), &g);
        assert!(p.forecast.available);
        assert_eq!(p.forecast.nearest_days, None, "nearest: {} in {:?}", p.forecast.nearest_label, p.forecast.nearest_days);
        assert_eq!(p.forecast.byte_amber_days, None);
        assert_eq!(p.disk_gate, "GREEN");
        assert!(!p.disk_gate_action.contains("FORECAST"), "action: {}", p.disk_gate_action);
        let out = render(&p);
        assert!(!out.contains("FORECAST AMBER"), "render:\n{}", out);
    }

    #[test]
    fn forecast_filling_volume_projects_volume_red() {
        // A 100 GiB volume at 12% free (gate AMBER by the volume
        // lens), used growing +5 GB/day: the RED level (10% free)
        // is a real, near crossing and the forecast names it as
        // the volume lens's. The AMBER level is already behind
        // the current reading, so it is the gate's verdict, not
        // a projection — it must not appear as a 0.0-day crossing.
        let gib = 1_073_741_824u64;
        let total = 100 * gib;
        let v = vol("/data", total, 88 * gib, 12 * gib);
        let g = GateInputs { volume: Some(v), files_root: "/data".to_string(), config: GateConfig::default(), roster: vec!["aletheia-core".to_string(), "rock-mountain".to_string()], draw_seed: 42, hub_health: None, egress_health: None, scheduler_load: None, capture_verdict: None, bars_verdict: None };
        let hist = vec![obs(1, 85.0, "AMBER", 10), obs(2, 90.0, "AMBER", 10)];
        let f = forecast_gate(&hist, &g.config, Some(total));
        assert!(f.available);
        assert_eq!(f.nearest_label, "volume RED (10% free)");
        let nd = f.nearest_days.unwrap();
        assert!(nd > 1.2 && nd < 1.5, "red crossing {} should be ~1.3 d", nd);
        // Via compute: the gate is already AMBER (the lens owns
        // the present) and the RED crossing is ~1.3 days out —
        // inside the 3-day window, so v1.9.2's second escalation
        // fires: AMBER -> FORECAST RED. (Pre-v1.9.2 this asserted
        // the gate stayed AMBER; that pinned behavior is exactly
        // what v1.9.2 supersedes.) The stale AMBER crossing is
        // still not reported as a projection.
        let p = compute(&[], &obs(2, 90.0, "AMBER", 10), &hist, (0.0, 0.0), &g);
        assert_eq!(p.disk_gate, "RED");
        assert!(p.disk_gate_action.starts_with("FORECAST RED"), "action: {}", p.disk_gate_action);
        assert_eq!(p.forecast.nearest_label, "volume RED (10% free)");
        assert_eq!(p.forecast.nearest_red_label, "volume RED (10% free)");
    }

    #[test]
    fn forecast_quota_crossing_named_quota() {
        // Quota lens on (the VM's configuration), used growing
        // +10 GB/day toward the configured ceilings: the crossing
        // is named as the quota lens's, in the config's numbers —
        // the words "byte AMBER" and any hardcoded level are gone
        // from the forecast path.
        let cfg = gin_quota().config;
        let hist = vec![obs(1, 80.0, "GREEN", 10), obs(2, 90.0, "GREEN", 10)];
        let f = forecast_gate(&hist, &cfg, None);
        assert!(f.available);
        assert_eq!(f.nearest_label, "quota AMBER (95 GB)");
        let nd = f.nearest_days.unwrap();
        assert!(nd > 0.4 && nd < 0.6, "quota amber {} should be ~0.5 d", nd);
        assert_eq!(f.byte_amber_days.map(|d| (d - 0.5).abs() < 0.01), Some(true));
        // And with the quota lens off, the same series projects
        // no byte crossing at all — the ceiling does not exist
        // for a node that has not configured it.
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert_eq!(f.byte_amber_days, None);
        assert_eq!(f.nearest_days, None);
    }

    #[test]
    fn forecast_median_damps_single_interval_whipsaw() {
        // The real disk-watch series, 2026-11-08 → 2026-11-12
        // (the 2026-11-13 nightly evaluation). Interval file
        // rates: +124,074, +59,021, +5,372, +7,064 per day. The
        // pre-v1.2.1 forecaster read only the last interval:
        // 7,064 files/day, file AMBER ~9.9 days out — after
        // reading ~1.4 days out on the 2026-11-10 interval and
        // ~14 days out on 2026-11-11's. The median of the four
        // intervals is 33,042.5 files/day: file AMBER ~2.1 days
        // out, a warning that reflects the series, not the last
        // day's mood.
        let d = |day: i64| days_from_civil(2026, 11, day);
        let hist = vec![
            obs(d(8), 71.01, "GREEN", 834_350),
            obs(d(9), 77.46, "GREEN", 958_424),
            obs(d(10), 81.45, "GREEN", 1_017_445),
            obs(d(11), 82.47, "GREEN", 1_022_817),
            obs(d(12), 84.16, "GREEN", 1_029_881),
        ];
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert!(f.available);
        assert_eq!(f.intervals, 4);
        assert_eq!(f.span_days, 4.0);
        assert_eq!(f.files_per_day, 33043.0);
        assert_eq!(f.gb_per_day, 2.84);
        assert_eq!(f.nearest_label, "file AMBER (1,100,000)");
        let nd = f.nearest_days.unwrap();
        assert!(nd > 2.1 && nd < 2.14, "median crossing {} should be ~2.12 d", nd);
        // The contrast, stated in the same test: the last
        // interval alone still rates 7,064 files/day when it is
        // the only interval there is (two-observation history).
        let f1 = forecast_gate(&hist[3..], &GateConfig::default(), None);
        assert_eq!(f1.intervals, 1);
        assert_eq!(f1.files_per_day, 7064.0);
        let nd1 = f1.nearest_days.unwrap();
        assert!(nd1 > 9.8 && nd1 < 10.0, "single-interval crossing {} should be ~9.9 d", nd1);
    }

    #[test]
    fn forecast_window_excludes_old_spike() {
        // Nine observations: one +400,000-file interval, then
        // +1,000/day. The window keeps only the most recent
        // FORECAST_WINDOW_INTERVALS intervals, so the spike —
        // eight intervals back — is out of the rate entirely,
        // not merely damped by the median.
        let mut hist = vec![obs(1, 10.0, "GREEN", 100_000), obs(2, 10.0, "GREEN", 500_000)];
        for day in 3..=9_i64 {
            hist.push(obs(day, 10.0, "GREEN", 500_000 + (day as u64 - 2) * 1_000));
        }
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert!(f.available);
        assert_eq!(f.intervals, FORECAST_WINDOW_INTERVALS);
        assert_eq!(f.files_per_day, 1000.0);
        assert_eq!(f.gb_per_day, 0.0);
    }

    #[test]
    fn version_stamps_derive_from_the_build() {
        // v1.7.2: PLAN_VERSION is never a hand-written literal —
        // it is the Cargo manifest version with the v prefix, so a
        // release bump moves every stamp at once and no banner can
        // drift behind the build (the "qexo v1.4.0" help/status
        // prints on the v1.7.1 binary). If this fails, someone
        // re-hardcoded a stamp.
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert_eq!(PLAN_VERSION, format!("v{}", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn fair_draw_picks_only_roster_nodes_and_covers_them() {
        // v1.7.3: heavy placements draw from the roster — every
        // pick is a roster node, and across seeds every roster
        // node is picked (no hidden default, no starved node).
        let tasks = vec![task("1.1.1/1.1.1/1.1.1", "cargo build the thing")];
        let cur = obs(100, 10.0, "GREEN", 100);
        let mut seen = std::collections::HashSet::new();
        for seed in 0..300u64 {
            let mut g = gin();
            g.draw_seed = seed;
            let p = compute(&tasks, &cur, &[], (1024.0, 0.5), &g);
            let exec = &p.rows[0].execution;
            assert!(exec.starts_with("ranch:"), "unexpected execution: {}", exec);
            let node = exec.trim_start_matches("ranch:");
            assert!(g.roster.iter().any(|n| n == node), "pick {} not in roster", node);
            assert_eq!(p.draw_picks, vec![node.to_string()]);
            seen.insert(node.to_string());
        }
        assert_eq!(seen.len(), 3, "draw never picked some roster node: {:?}", seen);
    }

    #[test]
    fn fair_draw_is_reproducible_from_its_receipt() {
        // The receipt (seed + roster) must regenerate the
        // plan's picks exactly — that is what makes the draw
        // auditable rather than a claim.
        let tasks = vec![
            task("1.1.1/1.1.1/1.1.1", "render the film"),
            task("1.1.1/1.1.1/1.1.2", "cargo test the suite"),
        ];
        let cur = obs(100, 10.0, "GREEN", 100);
        let g = gin();
        let a = compute(&tasks, &cur, &[], (1024.0, 0.5), &g);
        let b = compute(&tasks, &cur, &[], (1024.0, 0.5), &g);
        assert_eq!(a.draw_picks, b.draw_picks);
        assert_eq!(a.draw_seed, 42);
        assert_eq!(a.roster.len(), 3);
        assert_eq!(a.draw_picks.len(), 2);
        assert!(a.rows[0].execution.contains(&a.draw_picks[0]));
        assert!(a.rows[1].execution.contains(&a.draw_picks[1]));
    }

    #[test]
    fn empty_roster_queues_heavy_and_names_it() {
        // v1.7.3: an empty roster is a named QUEUED outcome —
        // never a silent fallback to the old hub default.
        let tasks = vec![
            task("1.1.1/1.1.1/1.1.1", "render the film"),
            task("1.1.1/1.1.1/1.1.2", "cargo build the thing"),
            task("1.1.1/1.1.1/1.1.3", "answer a question"),
        ];
        let cur = obs(100, 10.0, "GREEN", 100);
        let mut g = gin();
        g.roster = Vec::new();
        let p = compute(&tasks, &cur, &[], (1024.0, 0.5), &g);
        assert!(p.rows[0].execution.starts_with("ranch:QUEUED"), "{}", p.rows[0].execution);
        assert!(p.rows[1].execution.starts_with("ranch:QUEUED"), "{}", p.rows[1].execution);
        assert_eq!(p.rows[2].execution, "vm:light-coordination");
        assert!(p.draw_picks.is_empty());
        let out = render(&p);
        assert!(out.contains("roster empty"), "render must name the empty roster:\n{}", out);
    }

    #[test]
    fn held_gate_precedes_the_draw() {
        // RED gate: heavy rows are HELD and consume no draw,
        // whatever the roster says.
        let tasks = vec![task("1.1.1/1.1.1/1.1.1", "cargo build the thing")];
        let cur = obs(100, 103.0, "RED", 100);
        let p = compute(&tasks, &cur, &[], (1024.0, 0.5), &gin_quota());
        assert_eq!(p.rows[0].execution, "HELD (disk gate RED)");
        assert!(p.draw_picks.is_empty());
    }

    #[test]
    fn roster_parsing_trims_dedups_and_tolerates_absence() {
        assert!(parse_roster(None).is_empty());
        assert!(parse_roster(Some("".to_string())).is_empty());
        assert_eq!(
            parse_roster(Some(" rock-mountain, aletheia-core ,rock-mountain,,".to_string())),
            vec!["rock-mountain".to_string(), "aletheia-core".to_string()]
        );
    }

    #[test]
    fn render_header_and_task_line() {
        // The old line's plan_human regression, on PlanData: the
        // renderer takes the whole plan value, header + task line.
        let p = compute(
            &[task("1.1.1/1.1.1/1.1.1", "film encode")],
            &obs(1, 71.0, "GREEN", 900_000),
            &[],
            (4096.0, 0.5),
            &gin(),
        );
        let out = render(&p);
        assert!(out.starts_with("qexo — placement plan\n"), "header missing");
        assert!(out.contains("[1.1.1/1.1.1/1.1.1] film encode"), "task line missing:\n{}", out);
        assert!(out.contains("disk gate: GREEN"), "gate line missing:\n{}", out);
        assert!(out.contains("900000 files under /staging"), "file line must name the counted root:\n{}", out);
    }

    // v1.9.6: the cached hub-health verdict.
    #[test]
    fn hub_health_parse_full_and_absent() {
        let h = parse_hub_health(Some("verdict=dark, day=20783, dark_streak=2, probe=fleet-ssh".to_string())).unwrap();
        assert_eq!(h.verdict, "dark");
        assert_eq!(h.day, 20783);
        assert_eq!(h.dark_streak, 2);
        assert_eq!(h.probe, "fleet-ssh");
        assert!(parse_hub_health(None).is_none());
        assert!(parse_hub_health(Some("day=20783, probe=fleet-ssh".to_string())).is_none(), "no verdict -> no cached verdict, never invented");
    }

    #[test]
    #[test]
    fn scheduler_load_parse_full_and_absent() {
        let l = parse_scheduler_load(Some("jobs=110, pileup=14, day=20790, source=cron-registry".to_string())).unwrap();
        assert_eq!(l.jobs, 110);
        assert_eq!(l.pileup, 14);
        assert_eq!(l.day, 20790);
        assert_eq!(l.source, "cron-registry");
        assert!(parse_scheduler_load(None).is_none());
        assert!(parse_scheduler_load(Some("pileup=3, day=20790".to_string())).is_none(), "no job count -> no census, never invented");
        let empty = parse_scheduler_load(Some("jobs=0, pileup=0, day=20790, source=cron-registry".to_string())).unwrap();
        assert_eq!(empty.jobs, 0, "a census of zero jobs is a real census");
    }

    #[test]
    fn scheduler_load_line_levels() {
        let cfg = GateConfig::default();
        let green = SchedulerLoad { jobs: 42, pileup: 3, day: 20790, source: "cron-registry".to_string() };
        assert!(scheduler_load_line(Some(&green), &cfg, 20790).contains("GREEN"));
        let amber = SchedulerLoad { jobs: 74, pileup: 3, day: 20790, source: "cron-registry".to_string() };
        let line = scheduler_load_line(Some(&amber), &cfg, 20790);
        assert!(line.contains("AMBER") && line.contains("stagger"), "amber names the staggering duty: {}", line);
        let red = SchedulerLoad { jobs: 110, pileup: 14, day: 20790, source: "cron-registry".to_string() };
        let line = scheduler_load_line(Some(&red), &cfg, 20790);
        assert!(line.contains("RED") && line.contains("no new jobs"), "red names the stop: {}", line);
        let piled = SchedulerLoad { jobs: 10, pileup: 9, day: 20790, source: "cron-registry".to_string() };
        assert!(scheduler_load_line(Some(&piled), &cfg, 20790).contains("RED"), "the pile-up lens alone can fire RED");
        assert!(scheduler_load_line(None, &cfg, 20790).contains("unavailable"));
    }

    fn hub_health_escalates_on_streak_and_age() {
        let h = HubHealth { verdict: "dark".to_string(), day: 20783, dark_streak: 2, probe: "fleet-ssh".to_string() };
        let line = hub_health_line(Some(&h), 20783);
        assert!(line.contains("ESCALATED"), "{line}");
        assert!(line.contains("fallback path"), "{line}");
        let stale = HubHealth { verdict: "unverified".to_string(), day: 20780, dark_streak: 1, probe: "relay".to_string() };
        assert!(hub_health_line(Some(&stale), 20783).contains("ESCALATED"), "age >= 1 day escalates");
    }

    #[test]
    fn hub_health_first_dark_and_alive_do_not_escalate() {
        let h = HubHealth { verdict: "dark".to_string(), day: 20783, dark_streak: 1, probe: "fleet-ssh".to_string() };
        let line = hub_health_line(Some(&h), 20783);
        assert!(!line.contains("ESCALATED"), "{line}");
        assert!(line.contains("cached verdict stands"), "{line}");
        let a = HubHealth { verdict: "alive".to_string(), day: 20782, dark_streak: 0, probe: "fleet-ssh".to_string() };
        let line = hub_health_line(Some(&a), 20783);
        assert!(line.starts_with("alive"), "{line}");
        assert!(line.contains("age 1d"), "{line}");
    }

    #[test]
    fn hub_health_plan_carries_the_line() {
        let mut g = gin();
        g.hub_health = Some(HubHealth { verdict: "dark".to_string(), day: 0, dark_streak: 3, probe: "fleet-ssh".to_string() });
        let cur = DiskObs { day: 0, used_gb: 10.0, level: "GREEN".to_string(), files: 10, top: Vec::new() };
        let p = compute(&[], &cur, &[], (1024.0, 0.5), &g);
        assert!(p.hub_health.contains("ESCALATED"), "{:?}", p.hub_health);
        let out = render(&p);
        assert!(out.contains(&format!("hub health: {}", p.hub_health)), "render:\n{out}");
        let p2 = compute(&[], &cur, &[], (1024.0, 0.5), &gin());
        assert!(p2.hub_health.contains("no cached verdict"), "{:?}", p2.hub_health);
    }

    // v1.9.8: the cached egress-health verdict.
    #[test]
    fn egress_health_parse_full_and_absent() {
        let h = parse_egress_health(Some("verdict=down, day=20784, fail_streak=12, probe=egress-proxy".to_string())).unwrap();
        assert_eq!(h.verdict, "down");
        assert_eq!(h.day, 20784);
        assert_eq!(h.fail_streak, 12);
        assert_eq!(h.probe, "egress-proxy");
        assert!(parse_egress_health(None).is_none());
        assert!(parse_egress_health(Some("day=20784, probe=egress-proxy".to_string())).is_none(), "no verdict -> no cached verdict, never invented");
    }

    #[test]
    fn egress_health_down_names_the_retry_discipline() {
        let h = EgressHealth { verdict: "down".to_string(), day: 20784, fail_streak: 12, probe: "egress-proxy".to_string() };
        let line = egress_health_line(Some(&h), 20784);
        assert!(line.contains("DOWN"), "{line}");
        assert!(line.contains("stop re-probing"), "{line}");
        assert!(line.contains("once per epoch boundary"), "{line}");
        assert!(line.contains("hold ranch-dependent dispatches"), "{line}");
    }

    #[test]
    fn egress_health_ok_and_degraded_do_not_hold() {
        let a = EgressHealth { verdict: "ok".to_string(), day: 20783, fail_streak: 0, probe: "egress-proxy".to_string() };
        let line = egress_health_line(Some(&a), 20784);
        assert!(line.starts_with("ok"), "{line}");
        assert!(line.contains("age 1d"), "{line}");
        let d = EgressHealth { verdict: "degraded".to_string(), day: 20784, fail_streak: 1, probe: "egress-proxy".to_string() };
        let line = egress_health_line(Some(&d), 20784);
        assert!(line.contains("once per epoch boundary"), "{line}");
        assert!(!line.contains("DOWN:"), "{line}");
    }

    #[test]
    fn egress_health_plan_carries_the_line() {
        let mut g = gin();
        g.egress_health = Some(EgressHealth { verdict: "down".to_string(), day: 0, fail_streak: 12, probe: "egress-proxy".to_string() });
        let cur = DiskObs { day: 0, used_gb: 10.0, level: "GREEN".to_string(), files: 10, top: Vec::new() };
        let p = compute(&[], &cur, &[], (1024.0, 0.5), &g);
        assert!(p.egress_health.contains("DOWN"), "{:?}", p.egress_health);
        let out = render(&p);
        assert!(out.contains(&format!("egress health: {}", p.egress_health)), "render:\n{out}");
        let p2 = compute(&[], &cur, &[], (1024.0, 0.5), &gin());
        assert!(p2.egress_health.contains("no cached verdict"), "{:?}", p2.egress_health);
    }

    // v1.9.10: bounded-capture verdict cache.
    #[test]
    fn capture_verdict_parse_full_and_absent() {
        let c = parse_capture_verdict(Some("verdict=accounted, tag=nf-run-b416, age_s=357, bound_s=1800, probe=lumora-lane-d".to_string())).unwrap();
        assert_eq!(c.verdict, "accounted");
        assert_eq!(c.tag, "nf-run-b416");
        assert_eq!(c.age_s, 357);
        assert_eq!(c.bound_s, 1800);
        assert_eq!(c.probe, "lumora-lane-d");
        assert!(parse_capture_verdict(None).is_none());
        assert!(parse_capture_verdict(Some("tag=nf-run-b416, age_s=357".to_string())).is_none(), "no verdict -> no cached verdict, never invented");
        assert!(parse_capture_verdict(Some("verdict=accounted, age_s=357".to_string())).is_none(), "no tag -> no cached verdict, never invented");
        let d = parse_capture_verdict(Some("verdict=accounted, tag=nf-run-b1".to_string())).unwrap();
        assert_eq!(d.bound_s, 1800, "the bound defaults to the 1,800 s survivor cap");
    }

    #[test]
    fn capture_verdict_accounted_inside_bound_reads_the_cache() {
        let c = CaptureVerdict { verdict: "accounted".to_string(), tag: "nf-run-b416".to_string(), age_s: 357, bound_s: 1800, probe: "lumora-lane-d".to_string() };
        let line = capture_verdict_line(Some(&c));
        assert!(line.contains("accounted"), "{line}");
        assert!(line.contains("do not re-diagnose"), "{line}");
    }

    #[test]
    fn capture_verdict_past_bound_expires() {
        let c = CaptureVerdict { verdict: "accounted".to_string(), tag: "nf-run-b416".to_string(), age_s: 1900, bound_s: 1800, probe: "lumora-lane-d".to_string() };
        assert!(capture_verdict_line(Some(&c)).contains("EXPIRED"));
        let e = CaptureVerdict { verdict: "expired".to_string(), ..c.clone() };
        assert!(capture_verdict_line(Some(&e)).contains("EXPIRED"));
        assert!(capture_verdict_line(None).contains("no cached verdict"));
    }

    #[test]
    fn capture_verdict_plan_carries_the_line() {
        let mut g = gin();
        g.capture_verdict = Some(CaptureVerdict { verdict: "accounted".to_string(), tag: "nf-run-b416".to_string(), age_s: 357, bound_s: 1800, probe: "lumora-lane-d".to_string() });
        let cur = DiskObs { day: 0, used_gb: 10.0, level: "GREEN".to_string(), files: 10, top: Vec::new() };
        let p = compute(&[], &cur, &[], (1024.0, 0.5), &g);
        assert!(p.capture_verdict.contains("accounted"), "{:?}", p.capture_verdict);
        let out = render(&p);
        assert!(out.contains(&format!("capture verdict: {}", p.capture_verdict)), "render:\n{out}");
        let p2 = compute(&[], &cur, &[], (1024.0, 0.5), &gin());
        assert!(p2.capture_verdict.contains("no cached verdict"), "{:?}", p2.capture_verdict);
    }

// v1.9.11: the bars verdict cache.
    #[test]
    fn bars_verdict_parse_full_and_absent() {
        let b = parse_bars_verdict(Some("verdict=held, candidate=emise-cac-v82, leg=identity, detail=validation PASS; identity FAIL tlm=0eba3da3 notlm=b841a5c3 complete-5000; census stall=1 rule0a=79 rule0b=10; exactness PASS; paired 49/46, day=20797, probe=rock-mountain".to_string())).unwrap();
        assert_eq!(b.verdict, "held");
        assert_eq!(b.candidate, "emise-cac-v82");
        assert_eq!(b.leg, "identity");
        assert!(b.detail.contains("tlm=0eba3da3"), "{}", b.detail);
        assert_eq!(b.day, 20797);
        assert_eq!(b.probe, "rock-mountain");
        assert!(parse_bars_verdict(None).is_none());
        assert!(parse_bars_verdict(Some("candidate=emise-cac-v82, leg=identity".to_string())).is_none(), "no verdict -> no cached verdict, never invented");
        assert!(parse_bars_verdict(Some("verdict=held, leg=identity".to_string())).is_none(), "no candidate -> no cached verdict, never invented");
    }

    #[test]
    fn bars_verdict_held_reads_the_cache_and_names_the_diagnosis() {
        // The real 2026-12-15 v82 verdict, re-verified identically
        // at EE 4791-4821: the line must turn a cycle check into a
        // cache read and name the owed diagnosis, not a re-run.
        let b = BarsVerdict { verdict: "held".to_string(), candidate: "emise-cac-v82".to_string(), leg: "identity".to_string(), detail: "validation PASS; identity FAIL tlm=0eba3da3 notlm=b841a5c3 complete-5000; census stall=1 rule0a=79 rule0b=10; exactness PASS; paired 49/46".to_string(), day: 20797, probe: "rock-mountain".to_string() };
        let line = bars_verdict_line(Some(&b), 20797);
        assert!(line.contains("HELD on the identity leg"), "{line}");
        assert!(line.contains("do not re-run the bars per cycle"), "{line}");
        assert!(line.contains("the owed act is the diagnosis of the identity leg"), "{line}");
        assert!(bars_verdict_line(None, 20797).contains("no cached verdict"));
    }

    #[test]
    fn bars_verdict_passed_stands_plain() {
        let b = BarsVerdict { verdict: "passed".to_string(), candidate: "emise-cac-v82".to_string(), leg: "paired".to_string(), detail: "validation PASS; identity PASS; census clean; exactness PASS; paired 49/46".to_string(), day: 20797, probe: "rock-mountain".to_string() };
        let line = bars_verdict_line(Some(&b), 20798);
        assert!(line.contains("passed"), "{line}");
        assert!(line.contains("age 1d"), "{line}");
        assert!(!line.contains("HELD"), "{line}");
    }

    #[test]
    fn bars_verdict_plan_carries_the_line() {
        let mut g = gin();
        g.bars_verdict = Some(BarsVerdict { verdict: "held".to_string(), candidate: "emise-cac-v82".to_string(), leg: "identity".to_string(), detail: "validation PASS; identity FAIL tlm=0eba3da3 notlm=b841a5c3 complete-5000".to_string(), day: 0, probe: "rock-mountain".to_string() });
        let cur = DiskObs { day: 0, used_gb: 10.0, level: "GREEN".to_string(), files: 10, top: Vec::new() };
        let p = compute(&[], &cur, &[], (1024.0, 0.5), &g);
        assert!(p.bars_verdict.contains("HELD on the identity leg"), "{:?}", p.bars_verdict);
        let out = render(&p);
        assert!(out.contains(&format!("bars verdict: {}", p.bars_verdict)), "render:\n{out}");
        let p2 = compute(&[], &cur, &[], (1024.0, 0.5), &gin());
        assert!(p2.bars_verdict.contains("no cached verdict"), "{:?}", p2.bars_verdict);
    }

    // v1.9.7: forecast growth-spike detection.
    #[test]
    fn growth_spike_flags_the_real_2026_12_07_interval() {
        // The real disk-watch series, 2026-12-03 -> 2026-12-07
        // (the 2026-12-08 nightly evaluation). Interval file
        // rates: +13,955, +9,775, +13,099, +35,769 per day;
        // the latest is ~2.7x the prior median (13,099).
        let d = |day: i64| days_from_civil(2026, 12, day);
        let hist = vec![
            obs(d(3), 96.82, "GREEN", 1_328_974),
            obs(d(4), 89.87, "GREEN", 1_342_929),
            obs(d(5), 90.61, "GREEN", 1_352_704),
            obs(d(6), 97.82, "AMBER", 1_365_803),
            obs(d(7), 99.56, "GREEN", 1_401_572),
        ];
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert!(f.available);
        let sp = f.growth_spike.clone().expect("the 2026-12-07 interval must flag as a spike");
        assert!(sp.files, "the file lens spiked: {sp:?}");
        assert!(!sp.bytes, "the byte lens did not: {sp:?}");
        assert_eq!(sp.latest_files_per_day, 35769.0);
        assert_eq!(sp.baseline_files_per_day, 13099.0);
        assert!(sp.multiple > 2.7 && sp.multiple < 2.8, "multiple {}", sp.multiple);
        // The plan carries and renders the spike.
        let cur = obs(d(7), 99.56, "GREEN", 1_401_572);
        let p = compute(&[], &cur, &hist, (1024.0, 0.5), &gin());
        assert!(p.growth_spike.contains("GROWTH SPIKE"), "{:?}", p.growth_spike);
        assert!(p.growth_spike.contains("35,769") || p.growth_spike.contains("35769"), "{:?}", p.growth_spike);
        let out = render(&p);
        assert!(out.contains("GROWTH SPIKE"), "render:\n{out}");
    }

    #[test]
    fn growth_spike_steady_series_stays_unflagged() {
        let d = |day: i64| days_from_civil(2026, 12, day);
        let hist = vec![
            obs(d(3), 90.00, "GREEN", 1_300_000),
            obs(d(4), 90.70, "GREEN", 1_313_000),
            obs(d(5), 91.40, "GREEN", 1_326_500),
            obs(d(6), 92.10, "GREEN", 1_339_000),
            obs(d(7), 92.80, "GREEN", 1_352_000),
        ];
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert!(f.available);
        assert!(f.growth_spike.is_none(), "{:?}", f.growth_spike);
        assert!(growth_spike_line(&f).starts_with("none"), "{}", growth_spike_line(&f));
    }

    #[test]
    fn growth_spike_byte_lens_and_floor() {
        // A byte spike over its floor flags on the byte lens.
        let sp = detect_growth_spike(1_000.0, 18.0, 1_000.0, 2.0, 4).expect("byte spike");
        assert!(sp.bytes && !sp.files, "{sp:?}");
        assert!(sp.multiple > 8.9 && sp.multiple < 9.1, "{}", sp.multiple);
        // A large multiple under the absolute floor is noise,
        // not a spike: 3x of a near-zero baseline stays home.
        assert!(detect_growth_spike(300.0, 0.3, 100.0, 0.1, 4).is_none());
        // A flat baseline still lets a real jump flag.
        let sp = detect_growth_spike(40_000.0, 0.5, 0.0, 0.5, 3).expect("flat-baseline spike");
        assert!(sp.files && sp.multiple == 0.0, "{sp:?}");
    }

    #[test]
    fn growth_spike_needs_a_baseline() {
        // Two observations = one interval: no prior interval,
        // no baseline, no spike — however large the jump.
        let d = |day: i64| days_from_civil(2026, 12, day);
        let hist = vec![
            obs(d(6), 97.82, "GREEN", 1_365_803),
            obs(d(7), 99.56, "GREEN", 1_401_572),
        ];
        let f = forecast_gate(&hist, &GateConfig::default(), None);
        assert!(f.available);
        assert!(f.growth_spike.is_none(), "{:?}", f.growth_spike);
        // Single-row history: the whole forecast degrades.
        let f1 = forecast_gate(&hist[1..], &GateConfig::default(), None);
        assert!(!f1.available);
        assert!(f1.growth_spike.is_none());
        assert!(growth_spike_line(&f1).starts_with("unavailable"), "{}", growth_spike_line(&f1));
    }
}
