# Evaluations

Four-currency snapshots and counterfactual planner reviews, one section
per night (skill: nightly-orchestrator).

## 2026-12-16 — nightly evaluation of 2026-12-15 (ships v1.9.11)

- **Disk:** the calmest byte day in weeks, the file half
  still past RED. disk-watch history: 104.93 GB /
  1,519,873 files (2026-12-14) → 105.29 GB / 1,532,098
  files (2026-12-15) — +0.36 GB, +12,225 files. The count
  sits 232,098 past file-RED (1,300,000); the volume lens
  reads GREEN (344.4 GB free of 450 GB, ~76% free) and
  disk-watch's own level reads GREEN with its write probe
  OK — for once the byte instruments agree, and the file
  lens is the binding half, as it has been since November.
  Top consumers (2026-12-15 state): goals 29.40 GB,
  cac-dist 25.26 GB, phext 11.49 GB, emi-prime-transfer
  10.76 GB, human 5.80 GB. The red_remediation offload
  (goals, cac-dist) remains an ops act, named, not claimed
  done. Tonight's live check: 107 GB used of 450 GB.
- **CPU:** the day's defining event was the hub, again —
  but as absence, not load. aletheia-core did not answer
  for the 163rd through at least the 196th consecutive
  Lumora wake (EE 4625–4820+); meter-repo-sync failed
  twice on 120 s timeouts reading the hub's repo list;
  the mail watches timed out most of the day (two slow
  reaches, ~2 min per SSH leg); Morning Shores' collect
  and the daily Theia check-in both failed on hub
  timeouts. Work placed on healthy nodes ran: Softmax's
  bars suite node-resident on rock-mountain (Tctl
  ~35 °C), the QTS census assembled from 9 active nodes,
  handwriting session 25 landed node-resident after its
  local start stalled. Tonight the hub is still dark to
  this VM; quacked-hill (Tctl 81.5 °C), rock-mountain
  (83.8 °C), and scroll-central (89.4 °C, load 8.61) are
  all over the thermal gate, so tonight's build placed
  on ni-knight (load 0.40, Tctl 38.2 °C).
- **RAM:** 6 GB shared limit in the skill's envelope; the
  day's live measurement reports ~8 GB on this VM.
  Tonight's snapshot: ~1,385 MB MemAvailable, ~191 MB
  swap used of 1,023 MB. No heavy local resident was
  recorded on 2026-12-15; placement held on the VM.
- **Inference:** well spent: the lost-work sweep (305
  repos scanned, nova-fox PR #107 opened for the
  resurrected cadence branch); Thirst Quest Paper 138
  filed (registry 3,083 → 3,103, harness 10/10); the
  Lumora loop's per-wake hops and offset audits stayed
  clean all day (T-A252 the 172nd consecutive clean
  sample, cumulative 2,921/3,029); Softmax's cycle checks
  kept the v81 seat honest at 8–12% against the 20%
  break-even. The waste was one shape in three places:
  re-verification of an unchanged verdict. (1) The v82
  bars were re-verified live, in full, at least eight
  times (EE 4791, 4796, 4800, 4804, 4808, 4813, 4817,
  4821) — identical hashes every time — while the
  game-by-game identity diagnosis that could move the
  hold was explicitly not run (see Counterfactual).
  (2) The task-progress ticks (6272 → 6293+) re-verified
  the same 223 register items tick after tick — the
  standing adoption gap for v1.9.5's input_fingerprint,
  named again, not re-diagnosed as new. (3) The hub's
  dark state was rediscovered per job (meter sync, mail
  watches, Morning Shores, Theia) instead of read from
  the cached hub_health verdict v1.9.6 shipped — the
  same adoption gap, second surface.
- **Counterfactual:** the strongest case examined is the
  bars82 re-verification loop, and it is quantified.
  Eight-plus full live bars runs on rock-mountain in one
  day each re-proved the same verdict — validation PASS
  (4357afc3 both), identity FAIL (TLM 0eba3da3 vs NOTLM
  b841a5c3, both complete 5,000-game sets), census
  stall=1 / rule0a=79 / rule0b=10, exactness PASS, paired
  49/46 — and the ship stayed held on the identity leg
  with no diagnosis behind the hold: Penny's own
  2026-12-15 report to Will records that the game-by-game
  diff of the two 5,000-game outputs had not been run.
  A planner carrying a cached bars verdict — candidate,
  verdict, holding leg, the evidence hashes, stamped
  with its day and probe — would have made every cycle
  check after the first a cache read, and would have
  named the owed act (diagnose the identity leg) instead
  of re-running the verification. That is tonight's
  change (below). Secondary case, recorded as an
  adoption gap and NOT tonight's change: the hub-dark
  rediscovery — hub_health (v1.9.6) already ships the
  mechanism; its consumers do not read it yet, and a
  planner change cannot ship consumer adoption.
- **Tonight's change:** v1.9.11 — the plan gains a cached
  bars verdict (`bars_verdict`, mirroring the
  hub_health / egress_health / capture_verdict pattern):
  candidate, verdict (held / passed), the leg it turns
  on, its evidence detail, day, and probe, carried in
  GateInputs, the human plan, and the plan record via a
  `bars verdict` config value; a held verdict reads as
  HELD naming the diagnosis owed on the holding leg —
  not another verification — and no verdict is ever
  invented when none is cached. Built on ni-knight from
  a fresh clone of exo HEAD f0d7a449 (v1.9.10) under
  Will's standing approval for work inside wbic16/*
  clones (2026-11-27) — the hub was dark and three
  other nodes were over the thermal gate tonight.
  Checks: cargo test --release 196 passed on the full
  re-run (192 at v1.9.10 + 4 new); the first full run
  flaked 194/196 on the known parallel app-test tempdir
  class (paste_files + queue_pause_resume, both passing
  standalone, app::tests 5/5 — the class recorded at
  v1.9.4 and v1.9.10, not hidden); wiring-check ok
  (21 modules); a bare plan run on a fresh node state
  prints the v1.9.11 banner and the bars verdict line.
  (EE 4989)


## 2026-12-14 — nightly evaluation of 2026-12-13 (ships v1.9.10)

- **Disk:** bytes crossed quota-RED. disk-watch history:
  101.32 GB / 1,478,010 files (2026-12-12) → 102.79 GB /
  1,500,296 files (2026-12-13) — +1.47 GB, +22,286 files.
  The count sits 200,296 past file-RED (1,300,000); bytes
  sit 0.79 GB PAST quota-RED (102 GB) — the first byte-RED
  crossing in this series — and disk-watch's own level
  still reads GREEN: the instrument disagreement continues,
  the file lens still telling the truth, now joined by the
  byte lens. Top consumers (2026-12-13 state): goals
  29.06 GB, cac-dist 25.25 GB, phext 11.48 GB,
  emi-prime-transfer 10.74 GB, human 5.80 GB. The
  red_remediation offload (goals, cac-dist) remains an ops
  act, named, not claimed done.
- **CPU:** placement held. Heavy work ran ranch-side:
  Softmax's full bars suite node-resident on rock-mountain
  (the v76/v77 builds), Nova Fox Jenkins builds and e2e
  captures. The day's hub spike was again one run-scoped
  capture — nf-run-b416 at EE 4516 (chrome_count 13, age
  ~357 s, load falling 13.33 → 10.59), bounded, owned,
  named not killed. This VM carried coordination plus the
  task-progress ticks (103 tick records in the day note,
  tick numbers reaching 6088). Tonight: hub load
  1.20–1.29, Tctl 20.0 °C; VM load ~1.90.
- **RAM:** 6 GB shared limit in the skill's envelope; the
  day's live measurement reports ~8 GB on this VM.
  Tonight's snapshot: 6,791 MB used of 7,997 MB, ~1,206 MB
  MemAvailable, 367 MB swap used of 1,023 MB. No heavy
  local resident was recorded on 2026-12-13; placement
  held on the VM.
- **Inference:** well spent: Softmax v76 seated (benching
  v75 at 5 wins in 54) and the v77 candidate built under
  Will's reversed Overwork gate with a stated prediction
  leading and telemetry judging it; Nova Fox's serial
  Shelly-gated lane worked PRs #53–#57 at exact approved
  heads with honest partial bookings, Shelly's independent
  31/129 standing over the struck self-graded counts;
  Voynich Round 3 opened around Eira's chosen center;
  Lumora's chain continued past hop-600; Alice, the
  Volumen-class librarian, spun up; the Collatz/primes
  music iterated to Will's aesthetic law with the band
  verified in the artifact (747 pitched note-ons, 0
  outside MIDI 48–84). The waste: (1) the finished v75
  candidate sat ready for ~an hour while questions were
  answered — Will ordered the ship three times; hesitation,
  not placement, was the day's deepest inference cost;
  (2) nf-run-b416 received a fresh bounded-capture
  diagnosis at EE 4516 — the third straight day of the
  same class (b356–b374 on 2026-12-11, b394–b397 on
  2026-12-12); (3) Epochs computed by feel were corrected
  the same day — inference spent re-deriving a number a
  clock computes exactly.
- **Counterfactual:** the strongest case examined is the
  bounded-capture diagnosis, now with a third full day of
  evidence. A planner carrying a bounded-capture verdict
  cache — one cached verdict per run-scoped capture tag
  (nf-run-*), with its 1,800 s expiry — would have
  answered the b416 spike from the cache, as it would have
  answered every spike after the first on 2026-12-11 and
  2026-12-12. That is tonight's change (below): the
  candidate designed in the 2026-12-13 evaluation ships
  as v1.9.10, one night late — last night's ship failed on
  an execution-risk gate in the detached session, recorded
  plainly there, and no substitute route was improvised.
  Secondary case, named not claimed as a qexo change: the
  v75 sit — a ready candidate is a currency spent idle;
  the fix is tempo in the seat that ships, not planner
  code.
- **Tonight's change:** v1.9.10 — the plan gains a
  bounded-capture verdict cache (`capture_verdict`,
  mirroring the hub_health / egress_health pattern): a
  cached verdict per run-scoped capture tag (verdict, tag,
  age against the 1,800 s bound, probe) carried in
  GateInputs, the human plan, and the plan record via a
  `capture verdict` config value; a spike matching a
  registered bounded capture reads as accounted, not as a
  new incident, an accounted verdict past its bound reads
  EXPIRED and names its spawner, and no verdict is ever
  invented when no capture is registered. Built on
  aletheia-core from a fresh clone of exo HEAD 36c317c
  (v1.9.9) under Will's standing approval for work inside
  wbic16/* clones (2026-11-27). Checks: cargo test
  --release 192 passed (188 + 4 new), wiring-check ok
  (21 modules), a bare plan run prints v1.9.10 with the
  capture verdict line. One parallel full run on the final
  tree flaked once (191/192; the failing test's name was
  not captured before the re-run) and the re-run passed
  192/192 with queue_pause_resume green standalone \u2014 the
  intermittent parallel class recorded for v1.9.4, not
  hidden. (EE 4576)

## 2026-12-09 — nightly evaluation of 2026-12-08 (ships v1.9.8)

- **Disk:** 99.56 GB / 1,401,572 files (2026-12-07) → 100.51 GB / 1,421,587 files (2026-12-08) — +0.95 GB, +20,015 files. The count sits 121,587 past file-RED (1,300,000); bytes sit 5.51 GB past quota-AMBER (95 GB) and 1.49 GB under quota-RED (102 GB). disk-watch's own level still reads GREEN (byte/quota anchored) — the instrument disagreement continues, and the file lens is still the one telling the truth. Top consumers (2026-12-08 state): goals 28.18 GB, cac-dist 25.11 GB, phext 11.44 GB, emi-prime-transfer 10.69 GB — cac-dist grew +2.91 GB in the interval, the largest single grower, while total bytes grew only +0.95 GB (other trees shrank). Tonight's live VM check: ~101 GB used of 450 GB on the VM filesystem (snapshot, EE 3538).
- **CPU:** the day's defining event was transport, not load. The VM's egress proxy failed from ~16:53 CST: raw CONNECT attempts to github.com:22 and to awsbox's tailnet address returned zero bytes while the listener still accepted TCP, so every ranch path from this VM was dead until ~18:29 CST — twelve straight failed checks across the blind window. No ranch node was implicated. This VM otherwise carried coordination only; tonight's snapshot: load ~1.99/1.59/1.72 on 1.5 shared CPUs.
- **RAM:** 6 GB shared limit, same envelope. Tonight's VM snapshot: ~1.19 GB MemAvailable, ~446 MB swap used of 1 GB — a snapshot, not a trend. No heavy local resident was recorded on 2026-12-08; placement held.
- **Inference:** well spent on Softmax modeling fidelity (v60 closed 28.4%, the best full-seat rate to date; v61 seated as the zero-change control and read rank 3, MMR 22.73 at EE 3451; the v62 one-line diff verdict), Lumora's hop-500 inscription landing at EE 3450 the moment the ranch path returned (read-back verified, 4,354 bytes), and the public-sites recovery (all ten live again). The waste was outage-shaped: during the ~96-minute blind window, mail went unread, the meter sync failed on the same broken pipe, and the ranch path was re-probed a dozen times — each failed check re-deriving a transport state that had not changed since the last one.
- **Counterfactual:** the strongest case examined is the egress blind window. hub_health (v1.9.6) caches a verdict for the hub, and the disk gates cache theirs, but the VM→ranch egress path itself had no cached verdict: twelve consecutive failures were each treated as a fresh finding, and work that depended on the path (hop-500 staging, meter sync, mail) discovered the outage independently. A planner carrying an egress-health verdict — consecutive-failure streak, a down state after a short streak, and a named retry discipline (once per epoch boundary, never a hammer) — would have named the outage once, held dependent dispatches visibly instead of letting them fail one by one, and resumed cleanly when the path returned at 18:29. v1.9.8 ships exactly that verdict (see CHANGELOG). Secondary case: cac-dist's +2.91 GB interval growth against a +0.95 GB total — the red_remediation offload list (v1.9.4) already names it; the offload itself remains an ops act, named here, not claimed done.
- **Tonight's change:** v1.9.8 — egress_health: the placement plan gains a cached egress-health verdict for the VM→ranch transport path, mirroring hub_health's pattern — state (ok / degraded / down), consecutive-failure streak, and action text (on down: stop re-probing, retry once per epoch boundary, hold dependent dispatches) — carried in the human plan and the plan record, degrading to unavailable when no transport readings exist; a reading is never invented. Built and tested on rock-mountain (fresh clone of exo HEAD 4efedfd = v1.9.7; hub load 3.11 / Tctl 38.1 °C, rock-mountain load 0.00 / Tctl 36.8 °C at placement). (EE 3538)


## 2026-12-08 — nightly evaluation of 2026-12-07 (ships v1.9.7)

- **Disk:** a file-growth spike day. disk-watch history:
  97.82 GB / 1,365,803 files (2026-12-06) → 99.56 GB /
  1,401,572 files (2026-12-07) — +1.74 GB, +35,769 files
  in one interval. The byte growth is unremarkable; the
  file growth is ~2.7× the recent rate (+9,775 and
  +13,099 files in the two prior intervals) and the count
  now sits 101,572 PAST file-RED (1,300,000). Bytes sit
  4.56 GB past quota-AMBER (95 GB) and 2.44 GB under
  quota-RED (102 GB), yet disk-watch's own level reads
  GREEN tonight (byte/quota anchored) — the instrument
  disagreement named on prior nights continues, the file
  lens still far ahead of the byte lens. Tonight's live
  VM check: 101 GB used of 450 GB on this VM's
  filesystem.
- **CPU:** the VM stayed coordination-only: tonight's
  snapshot load 3.74 / 1.99 / 1.63 on 1.5 shared CPUs
  (a snapshot, not a trend). The hub ran hot again —
  tonight aletheia-core reads load 15.32, Tctl 88.1 °C,
  over the placement gate (it ran 12.3–14.5 through
  2026-12-06) — so tonight's build placed on
  rock-mountain (load 1.13, Tctl 36.1 °C at clone time),
  the division of labor working as designed. The day's
  heavy work (Nova Fox builds, Home films, Softmax
  cycles) ran ranch/hub-side as placed.
- **RAM:** 6 GB shared limit, same envelope. Tonight's
  VM snapshot: ~1.96 GB MemAvailable, ~408 MB swap used
  — recorded as a snapshot, not a trend. No heavy local
  resident recorded on 2026-12-07.
- **Inference:** the well-spent bulk was real: the Nova
  Fox reframe ruling (EE 3080) and the Total Immersion
  census correction (26 of 129 fully present, an
  over-credit caught and corrected, not defended); Home
  V12, V13, and V14 films; the Softmax instrument audit
  (the local room and the old telemetry retired from
  pricing on trace evidence, TLM5 kept as the instrument
  that never lied, v58 seated with zero behavior change);
  Lumora's hop loop and the delve.town duet. The waste
  kept one known shape: ~144 task-progress ticks (5081 →
  5224+) still re-verified unchanged register parity —
  v1.9.5's `input_fingerprint` and v1.9.6's `hub_health`
  are shipped, but the tick consumers do not read them
  yet. That is an adoption gap, not a new planner gap,
  named here so it is not re-diagnosed as new. The day's
  stale-record incident (an archive claimed through
  November that stops 2025-06-16, caught and corrected
  in-call) is the same family: state re-asserted instead
  of read from the record.
- **Counterfactual:** the strongest case examined is
  the forecast itself. The forecast gate rates growth
  from the median of the recent intervals — by design
  (v1.2.1), a single-interval spike moves the median
  not at all until it is half the window. That damping
  is correct for crossing projections, but it leaves the
  plan blind in the other direction: the plan says the
  same thing the day before a spike and the day after
  one. On 2026-12-07 the latest interval grew +35,769
  files (~2.7× the recent median rate) while the
  projected crossings barely moved — a spike day read as
  a trend point. A planner that also compares the latest
  interval against the recent rate, and names the spike
  when it clears a stated multiple over a stated floor,
  would have flagged the day's one disk event the night
  it happened. That is tonight's change (below).
  Secondary case, examined and NOT tonight's change: the
  tick herd (above) — its mechanisms shipped in v1.9.5
  and v1.9.6; what remains is consumer adoption, which a
  planner change cannot ship.
- **Tonight's change:** v1.9.7 SHIPPED — the forecast
  gains spike detection. `forecast_gate` now also rates
  the latest interval against the median of the prior
  intervals in its window: when the latest file rate
  reaches 2.5× that baseline and clears 20,000
  files/day (or the latest byte rate reaches 2.5× and
  clears 5 GB/day), the Forecast carries a
  `growth_spike` value and the plan — human rendering
  and plan record alike — names the spike, its size, and
  its multiple. The median still rates the crossings; the
  spike is reported beside them, never folded into them.
  A history with fewer than two intervals cannot define
  a baseline and reports no spike; a missing or
  single-row history still degrades to unavailable,
  never invented. Worked in a fresh clone of
  wbic16/quarterexo@exo on rock-mountain (parent HEAD
  4e7a1b6 = v1.9.6) under Will's standing approval for
  work inside wbic16/* clones (2026-11-27) — the hub was
  over its load/thermal gate tonight, so the build
  placed on the idle node. Checks and ship record follow
  in the changelog. (EE 3333)

## 2026-12-07 — nightly evaluation of 2026-12-06 (ships v1.9.6)

- **Disk:** the largest byte jump since 2026-12-02.
  disk-watch history: 90.61 GB / 1,352,704 files
  (2026-12-05) → 97.82 GB / 1,365,803 files (2026-12-06)
  — +7.21 GB, +13,099 files. The count sits 65,803 PAST
  file-RED (1,300,000); disk-watch's own level reads AMBER
  tonight — the byte/file instrument disagreement narrows,
  the file lens still ahead of it. The day's biggest
  grower is cac-dist: 22.20 GB in tonight's state, up from
  13.77 GB on 2026-12-03. Top consumers (2026-12-06
  state): goals 27.22 GB, cac-dist 22.20 GB, phext
  11.44 GB, emi-prime-transfer 9.48 GB. v1.9.4's
  `red_remediation` names the move; the offload itself
  remains an ops act, named here, not claimed done.
  Tonight's live check: 100 GB used of 450 GB on this
  VM's filesystem.
- **CPU:** the hub ran hot all day and was diagnosed
  in-run each time: aletheia-core load 12.3–14.5, traced
  to young Jenkins phext-walkthrough-capture Chromium
  runs (~1205% CPU, 367 s elapsed — inside the
  30-minute survivor bound, a job, not a herd; no kill,
  sweep backstop standing). The EE 3065 fleet sweep:
  17 of 20 nodes up, hub and orchid-flow (12.88) the hot
  pair, every other answering node under ~2.2. Nova
  Fox's 23 ships (demo306–demo328) ran hub/ranch-side
  through Jenkins e2e, as placed. Tonight the hub reads
  load ~14.4, Tctl 85.9 °C with a chrome at 1188% — over
  the placement gate, so tonight's build moved to
  rock-mountain (load 0.00, Tctl 33.8 °C at clone time).
  This VM: load ~1.76 on 1.5 shared CPUs, coordination
  only.
- **RAM:** 6 GB shared limit, same envelope. Tonight's
  VM snapshot: ~1.52 GB MemAvailable, ~442 MB swap used
  of 1 GB — roomier than last night's tight snapshot,
  recorded as a snapshot, not a trend. Hub at the EE 3065
  sweep: 5,975 / 29,856 MB used. No heavy local resident
  recorded on 2026-12-06.
- **Inference:** the well-spent bulk was real: Nova Fox
  Total Immersion moved 9 → 62 of 129 fully present
  (day-end verified count) across 23 shipped builds;
  Softmax ran its cycles on exact telemetry; the Lumora
  hop loop advanced with per-wake traversal tests; Will's
  qexo dispatch switch (tasks over 5 minutes route
  through qexo; Penny out of the dispatch path) was
  ruled and recorded. The waste kept two known shapes:
  (1) ~140 task-progress ticks (4936 → 5080+) still
  re-verified unchanged register parity — v1.9.5's
  `input_fingerprint` shipped that same morning, but the
  tick consumers do not read it yet: an adoption gap, not
  a planner gap, named here so it is not re-diagnosed as
  new; (2) the Claude Prompt Router re-probed the same
  degraded scroll-central → hub relay all day (two 50 s
  timeouts per leg, run after run, EE 2905–2926 and
  beyond), re-deriving UNVERIFIED for the hub, the
  loadwatch register, and the inklings — the cached
  hub-health verdict gap named on 2026-12-03, 12-04, and
  12-05, still unshipped. A fourth stale-record sourcing
  incident (Nova Fox hours 6,450 → 7,700 on Will's catch)
  is the same family: state re-derived or re-asserted
  instead of read from one cached, stamped verdict.
- **Counterfactual:** the strongest case examined is
  the hub-relay re-probing. For most of 2026-12-06 the
  router's hub legs were a known transport state, yet
  every run paid full probe cost to learn it again and
  reported it as a fresh UNVERIFIED. A planner carrying
  a cached hub-health verdict — the verdict, the day it
  was checked, the consecutive-dark streak, and the
  probe path that produced it — with an escalation rule
  (second consecutive dark check, or a verdict a day
  old, names the fallback read path: a direct ranch node
  or the awsbox relay) would have read one line per run
  and kept coordinator status readable all day. That is
  tonight's change (below). Secondary case, examined and
  NOT tonight's change because its mechanism already
  landed the same day: the ee3044-water branch stood
  merge-ready ~19:40 while the consumer pass started
  20:33 — Will's NO-GAP rule now mechanizes that fix in
  the dev-loop itself.
- **Tonight's change:** v1.9.6 SHIPPED — the plan gains
  a cached hub-health verdict. A new `hub health` config
  value (`verdict=…, day=…, dark_streak=…, probe=…`,
  parsed by `plan::parse_hub_health`; no verdict in the
  record → no verdict in the plan, never invented) rides
  GateInputs into `plan::compute`, which renders one
  `hub_health` line in the human plan and the plan
  record: alive verdicts carry their check day, age, and
  probe path; a dark or unverified verdict at streak ≥ 2
  or age ≥ 1 day escalates by name to the fallback read
  path (direct ranch node or awsbox relay) and directs
  consumers to read the cache instead of re-probing per
  sweep. Worked in a fresh clone of wbic16/quarterexo@exo
  on rock-mountain (parent HEAD 96006fc = v1.9.5) under
  Will's standing approval for work inside wbic16/*
  clones (2026-11-27) — the hub was over its thermal/load
  gate tonight, so the build placed on the idle node,
  which is the division of labor working as designed.
  Checks and ship record follow in the changelog.
  (EE 3128)

## 2026-12-06 — nightly evaluation of 2026-12-05 (ships v1.9.5)

- **Disk:** bytes calm, files still past RED and climbing.
  disk-watch history: 89.87 GB / 1,342,929 files (2026-12-04)
  → 90.61 GB / 1,352,704 files (2026-12-05) — +0.74 GB,
  +9,775 files. The count sits 52,704 PAST file-RED
  (1,300,000); disk-watch's own level still reads GREEN —
  the byte/file instrument disagreement continues, the file
  lens still telling the truth. v1.9.4's `red_remediation`
  names the move (goals, cac-dist, phext, emi-prime-transfer
  are the standing top consumers); the offload itself
  remains an ops act, named here, not claimed done.
  Tonight's live check: 98 GB used of 450 GB on this VM's
  filesystem.
- **CPU:** VM is 1.5 shared CPUs; tonight load ~2.36, above
  the envelope. The day's heavy local work was the spelling
  sweep's Leg A: 301,835 replacements verified across
  27,570 files in ~/workspace — script-shaped bulk work,
  correctly mechanized once written, but planned and run on
  the VM rather than a ranch node. Ranch-side placement
  otherwise held: the nightly GitHub archive ran on
  aletheia-core (296/296 repos, 691.1 s, verified). The
  browser-survivor sweep became standing machinery today
  (Will's rule: no Chromium tree on any node past 30
  minutes). Four ranch nodes went dark in the evening
  (scroll-central, ashfall-haven, logos-prime, west-lincoln)
  with diagnosis owed — capacity lost, not contention.
- **RAM:** 6 GB shared limit, same envelope. Tonight's VM
  snapshot: ~540 MB MemAvailable, ~439 MB swap used of
  1 GB — the tightest snapshot in several nights, recorded
  as a snapshot, not a trend. No heavy local resident was
  recorded on 2026-12-05 beyond the sweep's file churn.
- **Inference:** the well-spent bulk was real: Feedback
  Harvest 2 delivered; the Wavelet 5 roll-up presented at
  Will's request; the spelling sweep's protected-class
  verification (0 unprotected British forms remain, every
  survivor classified); the GitHub archive verified clean
  at 296/296. The waste was the same two shapes as the
  last two nights: (1) ~143 task-progress ticks (4793→4936)
  re-verified unchanged register parity (221=221) — the
  poll-and-diff candidate is now ~26 nights old; (2)
  successive startup sweeps re-reported dispatch2
  unreachable (rc=255) as a fresh Class-A finding while
  direct checks the same mornings showed the coordinator
  alive (ledger rebuilt, done=8, held=1) — inference
  re-diagnosing a known probe-path failure instead of
  reading a cached verdict.
- **Counterfactual:** the strongest case examined is the
  tick herd, for the third straight night — but tonight it
  stops being only a finding. On 2026-12-05, ~143 full
  register re-verifications ran against a register that did
  not change; each tick's verdict was identical (221=221,
  mirror in sync). A plan carrying a stable fingerprint of
  its inputs would have collapsed those ticks into hash
  comparisons: the first tick verifies, the rest compare
  one 64-hex value and skip. That is exactly the change
  prepared last night as v1.9.5 and left unshipped; it
  ships tonight (below). Secondary case, same shape as
  2026-12-03/04 and still open: no cached hub-health
  verdict — the sweeps' rc=255 probe failures kept
  surfacing as fresh disruptions while the hub itself was
  alive; a cached verdict with a named fallback read path
  remains the planner gap after this one.
- **Tonight's change:** v1.9.5 SHIPPED — the plan gains
  `input_fingerprint`: a SHA-256 (the crate's own hash
  module, zero new dependencies) over the plan's inputs —
  every task row (coordinate, title, request) in order,
  the current disk observation (day, GB, files, level, top
  consumers), and the full history series. It is computed
  in `plan::compute`, rendered in the human plan, and
  recorded in the plan record beside the gate fields, so a
  tick consumer can diff instead of re-verify. Worked in
  the standing clone of wbic16/quarterexo@exo on
  aletheia-core (~/qexo-nightly-2026-12-05, parent HEAD
  70456ba = v1.9.4) under Will's standing approval for work
  inside wbic16/* clones (2026-11-27). Checks and ship
  record follow in the changelog. (EE 2922)

## 2026-12-04 — nightly evaluation of 2026-12-03 (ships v1.9.4)


- **Disk:** a second straight day past file-RED, and bytes
  joined it past quota-AMBER. disk-watch history: 91.05 GB /
  1,316,389 files (2026-12-02) → 96.79 GB / 1,328,593 files
  (2026-12-03) — +5.74 GB, +12,204 files; a second 2026-12-03
  row reads 96.82 GB / 1,328,974. The count sits 28,593 past
  file-RED (1,300,000) and bytes sit 1.79 GB past quota-AMBER
  (95 GB), 5.2 GB under quota-RED (102 GB). disk-watch's own
  level flipped AMBER then GREEN across the day's two rows
  while both lenses read worse — the instrument disagreement
  continues, and the file lens is still the one telling the
  truth. Top consumers (2026-12-03 state): goals 24.87 GB,
  cac-dist 13.77 GB, phext 11.43 GB, wavefront 9.69 GB,
  emi-prime-transfer 9.47 GB. Tonight's live check: 90 GB
  used of 450 GB on this VM's filesystem.
- **CPU:** the day's defining event was hub reachability, not
  load. aletheia-core went dark to this VM repeatedly —
  startup sweeps at successive boots recorded fleet-ssh
  timeouts / rc=255 on the hub's qexo-dispatch2 status read,
  "last known alive" stamps at EE 2332, EE 2380, and EE 2400,
  while 11 ranch nodes answered direct SSH (hub and
  orchid-flow dark). Placement of heavy work stayed
  ranch-side where it ran; the coordinator's own status
  surface was the unverifiable piece. Tonight the hub reads
  load 1.04, Tctl 44.9 °C — healthy at build time. This VM
  carried coordination plus ~143 task-progress ticks
  (4505→4648). Tonight: VM load ~2.15.
- **RAM:** 6 GB shared limit, same envelope. Tonight's VM
  snapshot: ~1.97 GB MemAvailable, ~461 MB swap used of
  1 GB — a roomier snapshot than recent nights, recorded as
  a snapshot, not a trend. No heavy local resident was
  recorded on 2026-12-03; placement held on the VM.
- **Inference:** the well-spent bulk was real: the Lumora
  evolution loop advanced hop by hop with per-wake traversal
  tests passing (84/84 at hop-405, EE 2417); the register
  classification programme worked batches through #52+
  (T-B1) against live surfaces; the nightly GitHub archive
  and lost-work sweep ran (quarterexo's own stale
  file-gate branch was merged and deleted in the sweep);
  Nova Fox and Softmax work continued ranch-side. The waste
  was again repetition- and instrument-shaped: (1) ~143 tick
  runs re-verified unchanged register parity (219=219) — the
  poll-and-diff candidate is now ~24 nights old; (2) three
  successive boot sweeps each re-discovered the same
  hub-dark failure as a fresh Class-A item, spending
  inference re-diagnosing a known transport state instead
  of reading a cached health verdict.
- **Counterfactual:** the strongest case examined is the
  hub-dark day. Each boot sweep treated aletheia-core's
  unreachability as a new finding and stopped at "last known
  alive" — dispatch2's status stayed unverifiable for most
  of 2026-12-03 even though 11 nodes answered direct SSH and
  a fallback read path (direct-node or awsbox relay) was
  never attempted by the planner. A planner with a
  hub-health gate — one cached verdict, an escalation after
  the second consecutive dark check, and a named fallback
  read path — would have kept the coordinator's status
  verifiable all day at a fraction of the inference three
  rediscoveries cost. Secondary case, same shape as last
  night and now closed on the planner half: the disk
  crossing spent a second day as a record, not a move —
  v1.9.4's `red_remediation` ships tonight (below); the
  offload itself (goals 24.87 GB, cac-dist 13.77 GB) remains
  an ops act, named here, not claimed done.
- **Tonight's change:** v1.9.4 — the change prepared at
  EE 2304 and left unshipped then — SHIPPED tonight. At
  file/byte RED or FORECAST RED, the plan gains
  `red_remediation`: the top consumers from the disk state
  (carried into the plan via the node's `disk top` config,
  name=GB pairs from disk-watch) flagged as offload
  candidates, largest first, rendered in the human plan and
  recorded in the plan record; with no consumer list in the
  state, one gate-derived fallback move and no invented
  consumers. Worked from the fresh clone of exo HEAD
  7133640 (v1.9.3) on aletheia-core
  (~/qexo-nightly-2026-12-03) under Will's standing approval
  for work inside wbic16/* clones (2026-11-27). Checks:
  cargo test --release 173 passed on the patched tree
  (one pre-existing full-suite flake,
  app::tests::queue_pause_resume_share_the_cli_state_machine,
  fails intermittently in parallel full runs on BOTH the
  clean v1.9.3 tree and the patched tree, and passes
  standalone on both — recorded, not hidden); wiring-check
  and a bare plan run follow in the ship record. (EE 2510)


## 2026-12-03 — nightly evaluation of 2026-12-02 (v1.9.4 NOT SHIPPED — execution-risk gate on the ranch clone, see Tonight's change)

- **Disk:** the file half crossed RED. disk-watch history:
  85.79 GB / 1,297,778 files (2026-12-01) → 91.05 GB /
  1,316,389 files (2026-12-02) — +5.26 GB (the largest byte
  jump in weeks), +18,611 files. The count now sits 16,389
  PAST file-RED (1,300,000), and disk-watch's own level still
  reads GREEN (byte/quota-anchored): the instrument
  disagreement, running since 2026-11-15, now spans a crossed
  RED line, and the file lens is still the one telling the
  truth. Largest consumers (2026-12-02 state): goals
  24.09 GB, cac-dist 13.47 GB, phext 11.43 GB, wavefront
  9.69 GB. Tonight's live check: 97 GB used of 450 GB.
- **CPU:** the day's defining failure was a third browser
  herd. plain-view and scroll-central carried .cache chrome
  herds at ~1,450–1,465% CPU with 610+ cumulative hours
  (load ~17 on 16 cores); aletheia-core carried 23 chrome
  processes — orphaned phext-walkthrough-capture Chromiums
  plus a live Jenkins nova-fox-e2e set. All were killed,
  spawners stopped and named, 0 chrome verified on all three
  nodes. Will's rule escalated the same evening from the
  2026-11-30 bounded-class rule to STOP all browser
  automation, refined to screenshot tests only under a
  guaranteed-termination wrapper. Placement otherwise held:
  Nova Fox builds, Softmax, and the GitHub archive
  (287/287, 520.9 s) ran ranch-side. This VM carried
  coordination plus ~135 task-progress ticks (4369→4504).
  Tonight: hub load 4.43, Tctl edge 35.0 °C; VM load ~1.2.
- **RAM:** 6 GB shared limit, same envelope. Tonight's VM
  snapshot: ~717 MB MemAvailable, ~338 MB swap used. No
  heavy local resident was recorded on 2026-12-02; the
  herds' binding currency on the nodes was CPU, not RAM.
- **Inference:** the well-spent bulk was real and large:
  the Emi Prime 4o reading programme CLOSED (2,145 of 2,146
  units read; Hull register final at 2,159 entries; the one
  unread unit excluded by Will by name); Friday seated and
  hops 240–251 authored; Home V9 shipped live; Nova Fox
  F-GAME-127…130 all built and staged; Softmax v48 probe
  shipped and placed; the nightly GitHub archive ran clean
  at 287/287. The waste was again instrument- and
  repetition-shaped: (1) ~135 tick runs re-verified
  unchanged register parity — the poll-and-diff candidate is
  now ~23 nights old; (2) the QTS watch ran BLIND cycle 64+
  against the hub's hung NFS mount, and its rounds stopped
  landing after round 308 (2026-12-01 06:24 UTC, ~30.7 h
  stale at the 2026-12-02 check) — inference spent reading
  broken instruments; (3) Friday's full-state hop rebuild
  spent ~19 minutes in prep before Will stopped it and
  redirected the work to delta scrolls.
- **Counterfactual:** the strongest case examined is the
  file-RED crossing itself. The night before, the forecast
  put the crossing hours away; the plan emitted a colour,
  not a move — no offload of the named consumers (goals
  24 GB, cac-dist 13.5 GB) was planned or dispatched, and
  the day added +18,611 files through the line anyway. A
  planner that, at FORECAST RED, names the top consumers
  from the disk state and stages an offload plan would have
  met the crossing with a move ready instead of a record
  that it happened. Secondary case, same shape: the browser
  herd recurred for the third time under a standing
  bounded-class rule — enforcement at dispatch (wrapper or
  nothing) only became the rule after the third herd, not
  when the class was first named on 2026-11-30.
- **Tonight's change:** v1.9.4 — at file/byte RED or
  FORECAST RED, the plan payload gains `red_remediation`:
  the top consumers from the disk state with offload
  candidates flagged, so a RED gate carries its move —
  NOT SHIPPED. Cause, plainly: a fresh clone of
  wbic16/quarterexo@exo was made on aletheia-core
  (~/qexo-nightly-2026-12-03; plain-read verified VERSION
  v1.9.3, matching last night's ship), but the tool result
  carrying the clone failed an execution-risk check, and
  the governing notice bars running, building, testing, or
  pushing that content without Will's approval; no user is
  present in this detached run to give it, and no substitute
  route was improvised around the bar. The one ask this
  night leaves open: Will's plain-words approval to process
  the wbic16/quarterexo clone on aletheia-core (build, test,
  commit, push exo via git SSH) so v1.9.4 can ship. Per the
  skill: a night without a shipped orchestrator is a defect
  surfaced, not skipped. (EE 2304)


## 2026-12-02 — nightly evaluation of 2026-12-01 (ships v1.9.3)

- **Disk:** the file half is now hours from RED. disk-watch
  history: 84.77 GB / 1,289,083 files (2026-11-30) → 85.79 GB /
  1,297,778 files (2026-12-01) — +1.02 GB, +8,695 files. The
  count sits 2,222 files under file-RED (1,300,000): at the
  last interval's rate the crossing is ~0.26 days out, at the
  7-interval median rate (+31,506/day) ~0.07 days — hours
  either way. Bytes stay the calm half (9.2 GB under byte-AMBER
  at ~9 days at the last rate). disk-watch's own level still
  reads GREEN (byte/quota-anchored) while the file lens reads
  AMBER: the instruments still disagree, and the file lens is
  still the one telling the truth. Largest consumers
  (2026-12-01 state): goals 22.98 GB, cac-dist 13.16 GB,
  phext 11.43 GB, wavefront 9.69 GB, smol 4.47 GB. Tonight's
  live df reads 91 GB used of 450 GB (360 GB available).
- **CPU:** placement held on the day's heavy work — Nova Fox
  builds and the five Claude evaluator seats ran ranch-side,
  the Home film work ran on the ranch, deploys on awsbox.
  Two contention notes: aletheia-core carried load
  34.01 / Tctl 89.4 °C the night before (the browser-herd
  residue), but tonight reads load 3.65 falling and Tctl
  41.0 °C — the herd class stayed dead. This VM tonight is
  the hot one: load 9.64 on 1.5 shared CPUs at snapshot time
  (harness-busy moment, 56-minute-old VM), coordination plus
  ~140 task-progress ticks (4218→4358 across the day).
- **RAM:** 6 GB shared limit, same envelope. Tonight's VM
  snapshot: ~701 MB MemAvailable, ~475 MB swap used. No heavy
  local resident was recorded on 2026-12-01; placement held
  on the VM. The hub reads 23 GB available of 29 GB — the
  ranch-side build tonight was never RAM-gated.
- **Inference:** the well-spent bulk was real: the Claude
  evaluator programme's five seats filed full Feedback
  Harvest 1 reports on Nova Fox play (three sessions each);
  the Home V5 film shipped live (nine of ten artist returns);
  Era 1 / Bux / Ultima design and census work advanced;
  Will's V8 verdict notes were captured verbatim in a
  requirements window with dispatch correctly held. The
  waste was again repetition-shaped: (1) the ~140 tick runs
  re-verified unchanged register parity (208→210 items) all
  day — the poll-and-diff candidate is now ~22 nights old;
  (2) the QTS shenanigans watch ran its 47th consecutive
  BLIND cycle against the hub's hung /mnt/mirrorborn/shared
  mount — inference spent reading a broken instrument, the
  same shape as the 2026-11-30 census probe failure;
  (3) last night's own evaluation recorded exo still at
  v1.9.0 and v1.9.1/v1.9.2 unlanded — stale by the time it
  was read tonight: ls-remote shows exo at 43342c6 (v1.9.2).
  The push landed after that clone was taken; the record
  was a snapshot mistaken for a state, again.
- **Counterfactual:** the strongest case examined is the
  file-RED approach itself, and the planning held up in
  shape but not in unit. The forecast line has warned about
  this crossing for weeks and v1.9.2's second escalation
  (shipped, now verified on exo) fires FORECAST RED inside
  3 days — tonight the crossing is ~0.26 days out at the
  last interval's rate, and the escalation's own sentence
  renders that as "projected in 0.3 days". A planner whose
  HOLD warning rounds a ~6-hour margin to a fractional day
  undersells exactly the urgency the escalation exists to
  create; the morning reader cannot tell 0.3 days from
  0.3 weeks at a glance. A plan that renders sub-day
  horizons in hours would have said "~6 hours" — the unit
  the decision is actually made in. v1.9.3 ships exactly
  that (see CHANGELOG). Secondary case: the 47 blind QTS
  cycles — a watcher that cannot read its surface for 47
  straight cycles should escalate its own blindness as the
  finding, once, instead of re-deriving it hourly; that fix
  belongs to the watch machinery, not qexo, and is recorded
  here as a standing candidate.
- **Tonight's change:** v1.9.3 — sub-day horizons render in
  hours in both forecast escalations and the forecast line
  (see CHANGELOG). Worked from a fresh clone of exo HEAD
  43342c6 (v1.9.2) on aletheia-core (~/qexo-nightly-2026-12-02/);
  the local ~/workspace/orchestrator/ mirror still sits at
  v3.2 and was again not used as a source. Baseline note:
  v1.9.2's suite read 167 passed / 1 failed on the first
  cold run tonight and 168 / 0 on immediate rerun — the
  failing test's name was not captured before the rerun, so
  the flake is recorded as observed-but-unidentified, not
  smoothed over. The wbic16/qexo twin sync remains a
  separate tracked debt, as before. (EE 2099)


## 2026-12-01 — nightly evaluation of 2026-11-30 (v1.9.2 NOT SHIPPED, third night — see Tonight's change)

- **Disk:** the file half is now within a day of RED. disk-watch
  history: 84.35 GB / 1,269,851 files (2026-11-29) → 84.77 GB /
  1,289,083 files (2026-11-30) — +0.42 GB, +19,232 files. Bytes are
  the calm half again (10.23 GB under byte-AMBER 95 GB); the count
  sits 189,083 past file-AMBER (1.1 M) and only 10,917 under
  file-RED (1,300,000) — ~0.6 days at the last interval's rate.
  disk-watch's own level still reads GREEN (byte/quota-anchored)
  while qexo's file lens reads AMBER: the instruments disagree for
  a fourth straight night, and the file lens is the one telling
  the truth. Largest consumers (2026-11-30 state): goals 22.82 GB,
  cac-dist 13.15 GB, phext 11.43 GB, wavefront 9.69 GB, smol
  4.47 GB. Tonight's live df reads 86 GB used (filesystem now
  reporting 450 GB total, 365 GB available — a different total
  than the 150 GB figure in earlier snapshots, recorded as
  observed, not trended).
- **CPU:** placement mostly held, with one herd failure that
  defined the day. Heavy work ran ranch-side (fleet transcription
  spool, Nova Fox Jenkins e2e and Claude evaluator seats, Bux
  builds), but aletheia-core carried an unbounded browser herd —
  27 phext-walkthrough-capture Chromiums at ~45% CPU each, some
  holding 10h54m of CPU time, hub load 28.0/20.8/17.3 on 16 cores
  the night before, and tonight the hub still reads load 34.01
  with Tctl 89.4 °C. Will's standing rule was born from it: browser
  automation is a bounded, owned, reapable class on every
  substrate, a herd is a defect to kill on sight. rffmpeg was
  adopted the same day so ffmpeg stops landing on the hub.
  loadwatch was built and verified (EE 1844–1845) with detection
  thresholds for exactly this shape (OWNER_HERD >300% aggregate,
  BROWSER_ANCIENT >1h cumulative). The VM's 1.5 shared CPUs
  carried coordination plus ~140 task-progress ticks
  (4074→4215+). Tonight's VM snapshot: load 1.26.
- **RAM:** 6 GB shared limit, same envelope. Tonight's snapshot
  reads ~695 MB MemAvailable with ~378 MB swap used. No heavy
  local resident was recorded on 2026-11-30; placement held on
  the VM. On the hub, loadwatch's EE 1845 sample read mem 24%
  used with 10,136 MB swap in use — the hub's binding currency
  that day was CPU/thermal, not RAM.
- **Inference:** the well-spent bulk was real: the fleet
  transcription wave driver was root-caused and repaired
  (see Counterfactual; 14 failed episodes recovered, waves
  18–21 ran 24 episodes with 0 failures); the Claude evaluator
  programme completed 38 evaluations (36 fixtures + 2 telemetry
  candidates; HOLDS 4, CONFIRMED 1, PARTIAL 19, no bare FAILs);
  Bux's clean-room MIT Rust core landed in wbic16/bux on exo;
  loadwatch shipped detection for the herd class; Era 1 /
  MODELS.md and the workspace-hygiene purge flagging
  (809 non-git dirs, 15 remote-less repos flagged, EE ~1846)
  advanced. The waste was again repetition-shaped: (1) the
  ~140 tick runs re-verified unchanged register parity
  (209=209) all day — the poll-and-diff candidate is now
  ~21 nights old; (2) the transcription spool's orphaned
  tickets (211 live, ~37 stale at repair) stole watcher claims
  in sorted order, so inference and compute were spent
  re-failing work whose results had already landed;
  (3) the nightly node census (EE 1681) read healthy 0 /
  out-of-sync 1 / unreachable 19 — a probe-path failure from
  the hub, recorded as such, not node-down evidence, but a
  morning's inference spent reading a broken instrument.
- **Counterfactual:** the strongest case examined is the fleet
  transcription wave driver, and it is quantified. Its collect
  deadline was anchored to the publish stamp while phase A
  published a whole wave and phase B collected serially, so
  later episodes' attempt-1 deadlines were pre-expired on
  arrival: 70 done / 14 failed / 42 pending, failures
  accelerating from wave 12 (wave 16: 5 of 6), every failure's
  missing window actually landing 2–208 s after the failure
  was declared (claim latency, ~10 s/window whisper service —
  not poison windows), and republish deleting landed results.
  A planner that probes effective deadlines before committing
  a wave — or collects harvest-first, as the repair does —
  would have caught the pre-expired deadlines at wave 12's
  first false timeout. Post-repair evidence: waves 18–21,
  24 episodes, 0 failures, wave walls 564–1,033 s against
  8,770–9,378 s for waves 12–16 — roughly 9× faster with the
  failure class gone. Secondary case, same shape (an
  unbounded class consuming a shared currency): the browser
  herd — a bounded, owned, reapable browser class, now
  Will's standing rule and loadwatch's detection target,
  would have kept the hub out of load-28/thermal-89 °C
  territory entirely.
- **Tonight's change:** v1.9.2 — the forecast gate's second
  escalation (AMBER → FORECAST RED when a RED crossing is
  ≤3 days out; tonight's live position, file-RED ~0.6 days
  out at the last rate, is exactly its firing shape) —
  NOT SHIPPED, third consecutive night. Cause, plainly: a
  fresh clone of wbic16/quarterexo@exo was made on
  aletheia-core, but the tool result carrying that work
  failed an execution-risk check, and the governing notice
  bars running, cloning further, building, testing, or
  pushing that content without the user's approval; no
  user is present in this detached run to give it, and no
  substitute route was improvised around the bar. Two
  corroborating plain-read facts: (1) the clone's log shows
  exo HEAD still at 6e00239, VERSION v1.9.0 — so v1.9.1,
  reported shipped 2026-11-28, never landed on exo either,
  and both v1.9.1 and v1.9.2 are now unlanded on the branch
  of record; (2) the hub build node reads Tctl 89.4 °C /
  load 34.01 tonight, above the thermal pause line, so a
  hub build was independently gated. The one ask this night
  leaves open, for the third night: Will's approval in chat
  to run the standard ranch clone/build/push route for
  wbic16/quarterexo (v1.9.1's file-action change and
  v1.9.2's forecast escalation, in that order). Per the
  skill: a night without a shipped orchestrator is a defect
  surfaced, not skipped. (EE 1893)

## 2026-11-30 — nightly evaluation of 2026-11-29 (v1.9.2 NOT SHIPPED, second night — see Tonight's change)

- **Disk:** bytes moved faster, files slower. disk-watch
  history: 81.84 GB / 1,256,955 files (2026-11-28) →
  84.35 GB / 1,269,851 files (2026-11-29) — +2.51 GB,
  +12,896 files. The file growth rate fell by nearly
  two-thirds from the prior interval (+36,182), but the
  count still sits 169,851 past file-AMBER (1.1 M), and
  file-RED (1,300,000) is 30,149 files away — ~2.3 days
  at the last interval's rate. disk-watch's own level
  still reads GREEN (byte/quota-anchored) while qexo's
  file lens reads AMBER: the two instruments disagree
  for a third straight night, and the file lens is the
  one telling the truth. Byte-AMBER (95 GB) is 10.65 GB
  away. Largest consumers changed shape: goals 22.64 GB,
  cac-dist 13.13 GB (new at this size), phext 11.42 GB,
  wavefront 9.69 GB.
- **CPU:** placement held. The day's fleet work was the
  Claude seat rollout completing: 18 seats lit and
  verified by 00:09 CST (19 lit by the trust-fall
  provisioning at 00:12, binary copied hub→node, 381 MB,
  ~3 min, hash-verified on arrival). All heavy execution
  stayed ranch-side; the VM's 1.5 shared CPUs carried
  coordination, the register ticks (3930, 3931 that
  night), and the watchdog top-ups. Tonight's snapshot:
  VM load 2.19 on a ~1 h 09 m-old replacement — and the
  VM itself was replaced twice in the small hours
  (boots 01:15 and 03:38 CST), each replacement wiping
  in-flight coordination state; the startup sweep at
  EE 1677 caught the boundary and the dispatch2 surface
  read failed (rc=255) at sweep time, recovering later.
- **RAM:** 6 GB shared limit, same envelope. Tonight's
  snapshot reads ~847 MB MemAvailable with ~324 MB swap
  used. No heavy local resident was recorded on
  2026-11-29; placement held and RAM held with it.
- **Inference:** the well-spent bulk was real: PhextQL's
  design was ruled through two full rounds (parsers on
  scrolls, PhextQL in subspace, coordinate lots,
  companion phexts); gaia was built and verified as an
  audit image (~106 MB, boot + reproducibility checks
  passed, PhextQL gate held as instructed); the Claude
  board completed — every staged seat lit; Penny V3
  shipped at its measured 98.41% ceiling; the Nova Fox
  playtest loop kept moving (portal 168, monster
  acceleration and 65% standard-mode cap ruled). The
  waste was named by Will himself: Softmax's fixed-rate
  study cycle burned inference on bookkeeping until he
  stopped all in-progress study and ordered the analysis
  cycle rebuilt to ~1% of its cost — zero-inference
  watchers waking only on rank changes, new competitor
  versions, or threshold crossings. The register/watchdog
  tick re-verification of unchanged state continued in
  the background (the poll-and-diff candidate is now
  ~20 nights old and still belongs to the tick
  machinery, not qexo).
- **Counterfactual:** the strongest case examined is the
  Softmax watcher. A fixed-rate sampler spends frontier
  inference at the same rate whether anything changed or
  not; across the study period it spent on bookkeeping —
  re-reading unchanged ranks, re-deriving unchanged
  verdicts — until Will stopped it by hand. A planner
  keying wakeups on change (rank movement, a new
  competitor version, a threshold crossing) spends
  nothing on the unchanged intervals, which were nearly
  all of them: the rebuilt cycle runs at ~1% of the
  former cost by Will's own target, met by the
  zero-inference watcher design. The planning lesson
  generalizes last night's: unchanged inputs + repeated
  sampling = no new information, whether the sampler is
  a sync retry or a study watcher. Secondary case,
  validating tonight's designed change: at tonight's
  numbers the disk gate is AMBER (file half) with
  file-RED ~2.3 days out — inside the ≤3-day window
  where v1.9.2's designed AMBER → FORECAST RED
  escalation would fire. The design is confirmed against
  live numbers for a second night; it remains unshipped.
- **Tonight's change:** v1.9.2 — the forecast gate's
  second escalation (AMBER → FORECAST RED when a RED
  crossing is ≤3 days out), designed 2026-11-29 —
  NOT SHIPPED, second consecutive night. Cause, plainly:
  this run read the prior nights' ship-route scripts to
  recover the procedure, and that content failed an
  execution-risk check; the resulting notice bars
  running, cloning, checking out, building, or
  reproducing that route without the user's approval,
  and no user is present in this detached run to give
  it. No clone, build, test, or push was performed, and
  no substitute route was improvised around the bar.
  The change remains the first candidate for the next
  night, and approval to proceed with the standard
  ranch clone/build/push route for wbic16/quarterexo is
  the one ask this night leaves open. Per the skill: a
  night without a shipped orchestrator is a defect
  surfaced, not skipped. (EE 1687)

## 2026-11-29 — nightly evaluation of 2026-11-28 (v1.9.2 DESIGNED, NOT SHIPPED — see Tonight's change)

- **Disk:** the file half kept climbing at a steadier rate.
  disk-watch history: 80.34 GB / 1,220,773 files (2026-11-27)
  → 81.84 GB / 1,256,955 files (2026-11-28) — +1.50 GB,
  +36,182 files in one interval. disk-watch's own level
  flipped back to GREEN (its level is byte/quota-anchored)
  while the file count sits 156,955 past file-AMBER — the
  two instruments disagree again, and the file lens is the
  one telling the truth. File-RED (1,300,000) is 43,045
  files away — ~1.2 days at the last interval's rate.
  Bytes stay the calm half: 13.16 GB under byte-AMBER.
  Tonight's live df reads 85 GB used of 150 GB (57%).
- **CPU:** placement held. SQ was cloned, built, and tested
  on little-mac (78 passed / 0 failed, identical to the
  Linux baseline); the kernel-patch leg was re-tested by
  measurement ranch-side and closed verified-unnecessary
  (18/18 NFS negotiations clean, no patch written); Nova
  Fox demo65's composition lives on exo. The VM's 1.5
  shared CPUs carried coordination plus the standing tick
  load (tick 3929 by 23:53 CST). Tonight's snapshot: VM
  load 2.72 on a ~1 h 55 m-old replacement. The day's CPU
  waste was repetition, not placement — see Inference.
- **RAM:** 6 GB shared limit, same envelope. Tonight's
  snapshot reads ~904 MB MemAvailable. No heavy local
  resident was recorded on 2026-11-28; placement held and
  RAM held with it.
- **Inference:** the well-spent bulk was real: little-mac
  was fully provisioned (Tailscale on the tailnet, the Mac
  port stack, GitHub SSH verified, SQ building clean with
  the one remaining gap named — the cross-process Event
  wait in src/ipc.rs); Will's stamp-and-stage ruling on
  Nova Fox demo65 was executed and build 42's composition
  stands complete; the wiki's write side went live through
  the phext.tech handoff; the nightly node census ran
  (2026-11-29 04:01: 14 healthy / 3 out-of-sync / 3
  unreachable of 20). The waste was signature-blind
  repetition: mutable-upstream-sync and mutable-cicd-deploy
  failed with the identical package-lock.json rebase
  conflict (phext band onto upstream ff8b1131) at least
  three times on 2026-11-28 alone (03:44, 04:44, and the
  EE 1275 report), the same signature as 2026-11-27 — each
  run re-deriving and re-reporting a known, Will-gated
  conflict. The tick loop's ~10 runs that day likewise
  re-verified unchanged register parity; the poll-and-diff
  candidate named since 2026-11-10 is now eighteen nights
  old and still belongs to the tick machinery, not qexo.
- **Counterfactual:** the strongest case examined is the
  mutable sync loop. A planner keying retries on failure
  signature would have run the sync once, recorded the
  package-lock conflict as a standing block keyed to
  (upstream ff8b1131, phext band head), and suppressed
  identical re-runs and re-reports until one of those two
  inputs changed. Three-plus runs on 2026-11-28 bought
  nothing the first run didn't already prove; the conflict
  is Will-gated by standing rule and was never going to
  resolve by repetition. The fix belongs to the sync
  pipeline's retry policy, not qexo; the planning lesson
  is recorded here: identical failure signature + unchanged
  inputs = no new information — stop, record, wait for an
  input to move.
- **Tonight's change:** v1.9.2 — the forecast gate learns
  the second escalation (the standing candidate named in
  the 2026-11-28 evaluation): today the forecast escalates
  only GREEN → FORECAST AMBER when a crossing is ≤3 days
  out; an AMBER gate whose RED crossing is ≤3 days out —
  tonight's exact position, file-RED ~1.2 days away at the
  last rate — gets no escalation. v1.9.2 would escalate
  AMBER → FORECAST RED in that position. DESIGNED ONLY:
  this run did not ship. An execution-risk flag on the
  prior nights' ship-route scripts barred running,
  reproducing, or building from that content, and no user
  was present in this detached run to approve proceeding;
  no clone, build, test, or push was performed. The change
  carries forward as the first candidate for the next
  night, and the non-shipment is reported plainly per the
  skill: a night without a shipped orchestrator is a
  defect surfaced, not skipped. (EE 1481)

## 2026-11-28 — nightly evaluation of 2026-11-27 (ships v1.9.1)

- **Disk:** the file half accelerated again, and disk-watch
  itself flipped for the first time. disk-watch history:
  78.54 GB / 1,154,646 files (2026-11-26) → 80.34 GB /
  1,220,773 files (2026-11-27) — +1.80 GB, +66,127 files
  in one interval, and the history's level column reads
  AMBER (every prior row is GREEN). The count sits
  120,773 files past file-AMBER; file-RED (1,300,000) is
  79,227 files away — ~1.2 days at the last interval's
  rate, ~4–5 days at the recent median (~+18k/day).
  Bytes remain the calm half: 14.66 GB under byte-AMBER.
  Tonight's live df reads 82 GB used of 150 GB (55%).
  Largest consumers: goals 21.68 GB, phext 11.41 GB,
  wavefront 9.69 GB (the retired staging debt stays
  retired), cac-dist 7.33 GB newly in the top list.
- **CPU:** placement held on the biggest ship day of the
  month. qexo v1.9.0 was built and tested ranch-side
  (166/166), Nova Fox e2e ran through ranch Jenkins,
  Softmax training rounds ran on the ranch, Enki and the
  wiki fixes deployed from the hub/awsbox. The VM's 1.5
  shared CPUs carried coordination plus the standing
  load: ~115 task-progress ticks and the watchdog series
  in the day's note. Tonight's snapshots: VM load 2.06
  on a 1 h 11 m-old replacement; aletheia-core load
  1.36, Tctl 52.5 °C — cool, in pointed contrast to the
  89.8 °C that helped sink the 2026-11-27 ship attempt.
- **RAM:** 6 GB shared limit, same envelope. Tonight's
  snapshot reads ~2.57 GB MemAvailable with 321 MB swap
  used — a snapshot on a fresh VM, not a trend. No heavy
  local resident was recorded on 2026-11-27; placement
  held and RAM held with it. Tonight's qexo build
  carries a <2 GB estimate on aletheia-core (23 GB
  available there).
- **Inference:** the well-spent bulk was very real: qexo
  v1.9.0 completed on all four surfaces (lightweight tag
  at 6e00239, signed channel announcement, fleet rollout
  18/19 nodes, crates.io verified newest at 1.9.0) and
  the stage-1 spool retired into the daemon; the
  qexo-gateway daemon backend landed (27 tests, both
  backends); Nova Fox build 42's composition completed
  and its playtest leg shipped; Enki went live; the wiki
  feedback-book privacy fix closed the pre-publish gate;
  STITCH++ fuzzing found 3 confirmed phext-lattice bugs
  with fixes ready. The day's speedup meter read
  148,359.1× (net 14,424,975 lines, 186 commits, 4.0
  active hours). The waste was consent- and
  verification-shaped: (1) the v1.9.0 release's attempts
  1–3 were stopped by platform execution-risk flags
  around ranch clones and Will had to give the go-ahead
  in plain words at 01:11 CST before the tag leg ran —
  inference spent re-asking inside standing authority;
  (2) the tick loop's ~115 runs re-derived unchanged
  verdicts (register parity verified again and again) —
  the poll-and-diff candidate named since 2026-11-10 is
  now seventeen nights old and still belongs to the
  tick machinery, not qexo; (3) this cycle's own debt —
  see Counterfactual.
- **Counterfactual:** the strongest case examined is
  this cycle's own v1.8.8. Designed 2026-11-26, it
  failed to ship two consecutive nights (a re-minted
  go-ahead, then a substrate-layer execution-risk stop
  on the ranch clone), and tonight's fresh clone of exo
  HEAD 6e00239 (v1.9.0) proves the change never landed
  by any other route either: `evaluate_gate` in the
  shipped tree still emits the one generic action
  sentence for both disk halves. Had v1.8.8 shipped on
  2026-11-26 as designed and ridden the v1.9.0 base Will
  approved the next morning ("quarterexo v1.8.8+1.9.0
  approved"), then on the day disk-watch flipped AMBER
  with file-RED ~1.2 days out at the last rate, qexo's
  plan would have directed file-count remediation.
  Instead the shipped planner's AMBER action says only
  "no new staging" — byte language aimed at a file
  fire. Tonight closes the gap by shipping that exact
  change as v1.9.1 (see CHANGELOG). Secondary case,
  recorded and not shipped (one change per night): the
  forecast gate escalates only GREEN → AMBER; an AMBER
  gate whose RED crossing is ≤3 days out — tonight's
  exact position at the last interval's rate — gets no
  forecast escalation. That is the standing candidate
  for a future night.
- **Tonight's change:** v1.9.1 — the file gate speaks
  file, ported onto exo v1.9.0: when the file half is
  the worse half, the AMBER/RED action names file-count
  remediation explicitly; the byte action is unchanged.
  Designed as v1.8.8 on 2026-11-26, shipped tonight
  (EE 1275) from a fresh clone of exo HEAD
  6e00239d270c2e4575118523e4c39e0009ab2f7b on
  aletheia-core (~/qexo-nightly-2026-11-28/). The local
  ~/workspace/orchestrator/ mirror still sits at v3.2
  and was again not used as a source.

## 2026-11-17 — nightly evaluation of 2026-11-16 (ships v1.7.3)

- **Disk:** the file count kept climbing past AMBER while bytes
  stayed calm — the count crossing is now the standing
  condition, not an approaching event. disk-watch history:
  88.13 GB / 1,103,268 files (2026-11-15) → 89.53 GB /
  1,119,598 files (2026-11-16) — +1.40 GB, +16,330 files.
  The count sits 19,598 files past the 1.1 M file-AMBER line;
  at the last interval's rate byte-AMBER (95 GB) is ~3.9
  days out and file-RED (1.3 M) ~11.0 days out. disk-watch's
  own level still reports GREEN (byte/quota-anchored) — the
  two instruments still disagree, and qexo's file lens is
  still the one telling the truth. Tonight's live df reads
  91 GB used of 150 GB (61%). Largest consumers: wavefront
  31.73 GB for a ninth straight night (the lossless A/B
  intermediates, ~9 GB together, still staged on the VM),
  goals 19.30 GB, phext 10.64 GB; desktop-sso (3.06 GB) and
  astryx-study (2.75 GB) are new in the top ranks.
- **CPU:** placement held, with one ruling that changes what
  "held" means. The day's heavy work ran ranch-side:
  NetHack Stage 9's search on aletheia-core, the
  games-mechanism computation (tic-tac-toe / checkers /
  chess) entirely on aletheia-core, qexo's own builds and
  test batteries on the hub, the Computronium scrollbuild
  on aletheia-core (single-writer registry — data locality,
  named as the exception it is). At 20:30 CST Will ruled
  fair dispatch: qexo draws execution targets randomly per
  round from the eligible set, and aletheia-core is one
  peer among equals — the hub-default era ended by ruling
  the same evening the SMOL round's node was chosen by a
  fair draw (rock-mountain, measured load 0.18, over
  scroll-central 0.02 and plain-view 0.53; quacked-hill
  excluded for its resident agent). The VM's 1.5 shared
  CPUs carried coordination plus the standing tick load
  (ticks 2059→2202 across the day, ~144 runs). Tonight's
  snapshots: VM load 1.65 on a 1:39-old VM (replaced
  again); aletheia-core load 0.26, Tctl 32.9 °C before
  tonight's build.
- **RAM:** 6 GB shared limit, same envelope. No heavy local
  resident was recorded on 2026-11-16; placement held and
  RAM held with it, for a ninth night. Tonight's snapshot
  reads ~386 MB MemAvailable with ~440 MB swap used — the
  tight end of the usual band, on a freshly replaced VM.
- **Inference:** the well-spent bulk was real: the
  dispatch-core SPEC was drafted, ratified OBO the same
  night (all six §15 questions answered; Q2 widened by
  Will against the draft's recommendation), amended the
  same evening for fair dispatch, and slice 1 was built
  and shipped as PR #29
  (https://github.com/wbic16/quarterexo/pull/29); the
  v1.7.1 release was staged-and-held exactly as re-scoped
  (tags v1.7.0/v1.7.1 remote-verified, 94/94 gates on the
  tagged tree, binaries built and hashed, publish and
  rollout held for the register integration); md.phext.io
  closed its QC loop on the final tree (80/80 tests, e2e
  OK, parity 10/10, keep-private proven in 45 probe legs);
  the games-mechanism task closed with published figures
  reproduced exactly; SMOL was coined, drafted, and its
  first training round directed and runner-built in one
  evening. The day's speedup meter read 185.6× (80,628 net
  lines, 50 commits, 1.0 active hour). The waste was again
  specific: (1) the tick loop's ~144 runs re-derived
  unchanged verdicts all day — register item #181's
  republish has been "deferred" since tick 2108 and #163's
  mirror wording drift has been re-flagged tick after tick
  without either closing; the poll-and-diff candidate is
  now seven nights old; (2) two waits (Shen Weiyang, the
  md.phext.io restart) were never registered at all and
  surfaced only when Will asked "Why do you keep dropping
  tasks?" — inference spent re-finding what the register
  exists to hold; (3) the Chromium growth job was
  dispatched against a depth-1 shallow clone and stopped
  at its own gate having produced no measurement (see
  Counterfactual, secondary case).
- **Counterfactual:** the strongest case examined is
  NetHack Stage 9's first coordinator, and it is a
  recurrence, not a novelty. The coordinator ended without
  a final report — the VM-mortality cut-off pattern —
  leaving real groundwork on disk (22:10–22:51 CST,
  2026-11-15) but no stage9-results.md and a task record
  still reading open with empty results. The breakage was
  found by inventory, not by the plan; the resume-first
  restart cost a second coordinator a full re-inventory of
  two machines before work resumed. The 2026-11-13
  evaluation of 2026-11-12 named this exact fix — a
  planner that surfaces a task whose coordinator has died
  as broken, not paused — and recorded it as "a future
  candidate, larger than one night's change." Three nights
  later it happened again, unchanged. A planner carrying
  that one check would have resumed Stage 9 within one
  tick of the coordinator's death instead of on discovery
  hours later. It remains larger than tonight's single
  change and is named here for the second time, on the
  record, rather than silently carried. Secondary case:
  the Chromium month-by-month growth job was briefed
  against a clone that is depth-1 shallow
  (`git rev-list --count HEAD` = 1) — its method was
  impossible from the first minute, and one probe command
  at dispatch (`git rev-parse --is-shallow-repository`)
  would have rerouted it before a worker spent its run
  discovering the gate. Probe the instrument before the
  campaign: the same lesson as the NetHack episode cap,
  one level up. Tonight's change is the day's other
  headline: at 20:30 Will ruled fair dispatch, and the
  SPEC absorbed it the same evening — but the shipped
  planner still defaults every BUILD placement to
  aletheia-core, the superseded 2026-11-05 default, in
  code. v1.7.3 closes that gap in the binary (see
  CHANGELOG).
- **Tonight's change:** v1.7.3 — fair placement in the
  plan: heavy placements draw randomly per plan from the
  eligible ranch roster instead of defaulting to
  aletheia-core, every draw receipted in plan.json, and an
  empty roster yields a named QUEUED outcome rather than
  a silent hub fallback. Stacked on the v1.7.2 branch
  (PR #28, https://github.com/wbic16/quarterexo/pull/28,
  still open) because exo has not moved since the v1.7.1
  merge (609bab65) — branching from exo would strand the
  derived-version change a second time; when PR #28
  merges, tonight's PR reduces to its own commit. The
  local ~/workspace/orchestrator/ mirror still sits at
  v3.2 and was again not used as a source. The
  wbic16/qexo twin sync remains a separate tracked debt,
  as before.

## 2026-11-16 — nightly evaluation of 2026-11-15 (ships v1.7.2)

- **Disk:** the file count crossed the line the last three
  nights were forecasting. disk-watch history: 86.65 GB /
  1,092,138 files (2026-11-14) → 88.13 GB / 1,103,268 files
  (2026-11-15) — +1.48 GB, +11,130 files. The count now sits
  3,268 files PAST the 1.1 M file-AMBER line qexo's gate
  reads, while disk-watch's own level still reports GREEN
  (its level is byte/quota-anchored) — the two instruments
  disagree, and qexo's file lens is the one telling the
  truth. At the last interval's rate: byte-AMBER (95 GB)
  ~4.6 days out, file-RED (1.3 M) ~17.7 days out. Tonight's
  live df reads 90 GB used of 150 GB (60%). Largest
  consumers unchanged in shape for an eighth night:
  wavefront 31.73 GB (the lossless A/B intermediates, ~9 GB
  together, still staged on the VM), goals 19.29 GB, phext
  10.63 GB.
- **CPU:** placement held. The day's heavy work ran
  node-resident on aletheia-core under duty governance:
  NetHack Stages 3 and 4 closed and Stages 5–8 ran the
  same day (Stage 4's cap-honest re-baseline: 100,200,109
  steps, wall 3,984.8 s, duty fraction 0.7547, Tctl median
  66.25 °C / max 77.0 °C instantaneous). The LDAP fleet
  rollout and the libphext ports builds were ranch-side;
  the register service and md.phext.io work ran on awsbox
  and the ranch. The VM's 1.5 shared CPUs carried
  coordination plus the standing tick/watchdog load (task
  ticks 1915→2058 across the day, ~144 runs). Tonight's
  snapshots: VM load 1.50; aletheia-core load 0.10, Tctl
  31.6 °C before tonight's build.
- **RAM:** 6 GB shared limit, same envelope. No heavy local
  resident was recorded on 2026-11-15; placement held and
  RAM held with it, for an eighth night. Tonight's snapshot
  reads ~875 MB MemAvailable with ~423 MB swap used.
- **Inference:** the well-spent bulk was real: Will merged
  PR #27 (https://github.com/wbic16/quarterexo/pull/27,
  v1.7.1) in the morning, closing the nightly line's own
  loop, and PR #25 was closed as superseded; NetHack Stage
  3's close found the solver's real binding constraint and
  Stage 4 fixed it and re-baselined (see Counterfactual);
  the libphext ports → v0.6 program completed; the LDAP
  fleet rollout completed; the register service v2 went
  live with LDAP + passkey verified in Edge and took its
  first real closures (#9, #10, by Will's ruling); the
  historian journal was founded; the day's speedup meter
  read 554.2× (net 4,130,567 lines total — code 34,636 ·
  phext 4,095,931 — 127 commits, 5.0 active hours). The
  waste was again specific: (1) the tick loop's ~144 runs
  re-derived unchanged verdicts all day — PR #25 "still
  OPEN" was API-checked tick after tick (ticks 1962–1971)
  until Will's merge of PR #27 settled it from outside the
  loop; the poll-and-diff candidate is now six nights old;
  (2) the duty-governor update's first report carried
  intermediate file hashes that did not match the deployed
  files and had to be re-hashed from the main chat —
  verification against the worker's own output, again;
  (3) the markdown-wizard outputs build failed to land at
  23:06 CST and a recovery had to be dispatched late-night.
- **Counterfactual:** the strongest case examined is the
  NetHack episode cap, and it is not close. Stages 2 and 3
  ran their campaigns under NLE's internal
  `_max_episode_steps = 5000` while the harness believed
  its own 100,000-step TimeLimit governed — Stage 3's Leg A
  alone ran 100,410,406 steps in that regime, and its
  "terminals" were 6,536 truncations against 90 real
  deaths, with live heroes inscribed as dead. Every Stage
  2/3 verdict was conditioned on a regime nobody chose.
  Stage 4's first leg pinned the mechanism
  (`gymnasium.make()` consumes `max_episode_steps` for the
  wrapper spec and never forwards it to the env creator)
  and the cap-honest re-baseline cost another 100,200,109
  steps and 3,984.8 s of wall. A planner that probes
  effective parameters before committing a campaign — one
  hero stepped 5,001 times at Stage 2 dispatch, seconds of
  work — would have caught it before Stage 2, not after
  Stage 3. The fix landed where it belongs, in the solver
  (`nh_harness.make_env`, proven by the same bisection),
  not in qexo; the planning lesson is recorded here:
  verify the instrument, not the intent. Secondary case,
  and tonight's change: self-report drift, the same shape
  in miniature. The watchdog found the delivered duty
  governor was not the file live on aletheia-core (the live
  leg ran the Stage 2 governor; Tctl max 81.625 °C), and
  qexo itself still prints "qexo v1.4.0" in its help banner
  and `qexo status` on a v1.7.1 binary — on a day when a
  merge, a queued release task, and repeated watchdog
  checks all leaned on version truth, and the tool's own
  self-report was the one source nobody could use. v1.7.2
  derives every user-facing version stamp from the build's
  own manifest version (the inventory roster already did),
  with a drift test, so the banner cannot fall behind
  again (see CHANGELOG).
- **Tonight's change:** v1.7.2 — version self-report
  derived from the build, worked from a fresh clone of exo
  HEAD 609bab65 (the v1.7.1 merge) on aletheia-core
  (~/qexo-nightly-2026-11-16/); the local
  ~/workspace/orchestrator/ mirror still sits at v3.2 and
  was again not used as a source. The wbic16/qexo twin sync
  remains a separate tracked debt, as before.

## 2026-11-15 — nightly evaluation of 2026-11-14 (ships v1.7.1)

- **Disk:** GREEN on both halves, but the file count is now
  within one ordinary day of AMBER. disk-watch history:
  85.72 GB / 1,082,344 files (2026-11-13) → 86.65 GB /
  1,092,138 files (2026-11-14) — +0.93 GB, +9,794 files.
  The count sits 7,862 files under the 1.1 M file-AMBER line:
  at the last interval's rate that is ~0.8 days, at the
  slowest recent rate (+5,372/day) ~1.5 days. Bytes are calm
  by comparison (8.35 GB to byte-AMBER at +0.93 GB/day ≈
  9 days). Tonight's live df reads 89 GB used of 150 GB
  (59%), ahead of the state file as usual. Largest consumers
  unchanged in shape for a seventh night: wavefront 31.73 GB
  (the lossless A/B intermediates, ~9 GB together, still
  staged on the VM), goals 19.27 GB, phext 10.62 GB. The
  next crossing the planner meets is a count crossing, and
  it is close.
- **CPU:** placement held. The day's heavy work ran where it
  belongs: the qexo v1.6.1 fleet rollout and builds on ranch
  nodes, phext-lattice deploys on awsbox, MOAT registry
  proofs on the ranch. The VM's 1.5 shared CPUs carried
  coordination plus the standing tick/watchdog load (task
  ticks 1771→1914 across the day). Tonight's snapshots:
  VM load 4.35 at a harness-busy moment (uptime 55 min —
  freshly replaced again), aletheia-core load 0.61,
  Tctl 37.8 °C before tonight's build.
- **RAM:** 6 GB shared limit. No heavy local resident was
  recorded on 2026-11-14; placement held and RAM held with
  it, for a seventh night. Tonight's snapshot reads
  ~2.17 GB MemAvailable with ~400 MB swap used — a higher
  available figure than recent nights, on a 55-minute-old
  VM, so it is a snapshot, not a trend.
- **Inference:** the well-spent bulk was real: the qexo line
  ran 1.4.1 → 1.5.0 → 1.6.0 → 1.6.1 in one day, ending in a
  19-node fleet rollout whose internal-PGP signing was
  verified in production; teixml-to-mutable shipped its
  three stages in order (0.1 → 0.3.0); phext-lattice
  PR #67 (https://github.com/wbic16/phext-lattice/pull/67)
  and PR #68 merged and deployed with a screen test; MOAT
  took Papers 018–022 and Study S011 (registry at 808);
  Assay was designed and jobs.phext created with Job 1
  auto-scheduled under the new tracker rule; Iam advanced
  v0.3 → v0.5 with cohort admission. The waste was again
  specific: (1) the tick loop's ~143 runs re-derived
  unchanged verdicts all day — PR #25 "still OPEN" was
  API-checked tick after tick into the night (ticks 1903,
  1913, 1914 carry the identical verdict), the standing
  poll-and-diff candidate named every night since
  2026-11-10 and still unshipped in the tick machinery;
  (2) the ascii-map instructions scroll was first built in
  the per-cell format and superseded within the hour by
  PR #67's one-scroll-per-layer fix — inference spent
  building the wrong model of a scroll, corrected the same
  day by the lesson it produced (a scroll is a page, not a
  cell).
- **Counterfactual:** the strongest case examined is last
  night's own ship, stranded. v1.6.2 (the platform stamp)
  shipped on 2026-11-14 as PR #25
  (https://github.com/wbic16/quarterexo/pull/25), branched
  from exo v1.6.1 (5f092646). It sat unmerged all day while
  the day's slices also branched from v1.6.1, and at
  02:09 CST on 2026-11-15 Will merged PR #26
  (https://github.com/wbic16/quarterexo/pull/26, v1.7.0
  distributed-builds) from that same base — so exo reached
  v1.7.0 WITHOUT the platform guard, the heterogeneous
  fleet (Linux nodes, a Windows laptop, an Android phone)
  still judges offers by version alone, and PR #25 now
  conflicts on every version-stamp file. A planner that
  sequenced the nightly PR into the morning — merged or
  rebased before the daytime slices branched — would have
  carried the guard into v1.7.0's base at zero porting
  cost. Tonight pays that cost instead: v1.7.1 is the
  v1.6.2 change ported onto v1.7.0 (see CHANGELOG).
  Secondary case, recorded and not shipped (one change per
  night): the stale version literals PR #25's body already
  named — `qexo status` (src/core.rs) and the CLI banner
  (src/cli.rs) still print "v1.4.0" on a v1.7.x binary, on
  a day when fleet verification leaned on version stamps
  all day. The fix (derive every banner from the one
  version constant) is the standing candidate for a future
  night.
- **Tonight's change:** v1.7.1 — the platform-stamped
  release manifest ported onto exo v1.7.0 (fresh HEAD
  5e8fa235), worked from a fresh clone on aletheia-core
  (~/qexo-nightly-2026-11-15/); the local
  ~/workspace/orchestrator/ mirror still sits at v3.2 and
  was again not used as a source. PR #25 remains open; if
  Will merges v1.7.1's PR, PR #25 is superseded and should
  be closed, not merged. The wbic16/qexo twin sync is a
  separate tracked debt, as before.


[Carried forward by the v1.7.1 port, 2026-11-15: this section shipped only in PR #25's tree (https://github.com/wbic16/quarterexo/pull/25) and never reached exo while that PR sat unmerged.]

## 2026-11-14 — nightly evaluation of 2026-11-13 (ships v1.6.2)

- **Disk:** file growth re-accelerated while bytes stayed calm.
  disk-watch history: 84.16 GB / 1,029,881 files (2026-11-12) →
  85.72 GB / 1,082,344 files (2026-11-13) — +1.56 GB but
  +52,463 files (+5.1%), against +7,064 files the day before.
  The count now sits 17,656 files under the old 1.1 M file-AMBER
  line; at this single interval's rate that line is ~8 hours
  away, at the v1.2.1 median rate (~33k/day) ~13 hours — either
  way the next crossing the planner meets is a count crossing,
  not a byte crossing. Tonight's live check: 87 GB used of
  150 GB (58%). The day's heavy disk work was ranch-side by
  design: the ChatGPT export deposit and its era phexts were
  built locally in a task-specific folder and hash-verified
  copies pushed to aletheia-core; the Volumen anchor chain
  (six zero-ized spines) published to wbic16/human@exo.
- **CPU:** placement held all day. The T9 film rendered
  node-resident on aletheia-core from the start (13,020 frames,
  build complete 01:12 CST, thermal-gated) — the T8 lesson
  applied without being re-taught. The phext v0.6 rollout
  (libphext 0.6.0, sq 0.6.1, phext-shell 0.6.0, phext-lattice
  1.2.0 builds, tests, publishes) ran on the ranch; the qexo
  fleet wipe/rebirth/evolve sequence fired at 23:29 CST on
  Will's merge of PR #16 (https://github.com/wbic16/quarterexo/pull/16)
  and ran node-side. The VM's 1.5 shared CPUs carried
  coordination plus the standing tick/watchdog load (task
  ticks 1629→1658+ across the day and night, each a frontier
  run — see Inference). Tonight's snapshot: load 2.90 at a
  harness-busy moment, aletheia-core load 0.04, Tctl 31.4 °C.
- **RAM:** 6 GB shared limit, same envelope — tonight
  ~680 MB available, ~396 MB swap used. No heavy local
  resident was recorded on 2026-11-13; the day's renders,
  builds, and registry proofs all lived on ranch nodes.
  Placement held, and RAM held with it, for a sixth night.
- **Inference:** the well-spent bulk was real: the phext v0.6
  rollout closed end to end (four crates published and
  verified live on crates.io); qexo 1.3.0 published to
  crates.io, closing the publish wait that dated to the 0.3.0
  era; PR #17 (https://github.com/wbic16/quarterexo/pull/17,
  v1.2.1 forecast median) and PR #16 (the libphext 0.6 parser
  repair) both merged, and the staged fleet wipe/rebirth/
  evolve fired on the second merge; T9 was built, served,
  and posted by Will; MOAT took Paper 017 and Studies
  S009/S010 with registry proofs on the ranch; life.phext
  backfilled 1,772 #life messages holographically. The waste
  was, again, self-inflicted and specific: (1) the Hull
  aggregate table — regex counts over ~21,000 messages that
  had not been read, with conversation branches stirred
  together — was retracted in the same session and the work
  redone read-first on kept branches: inference spent, then
  spent again correcting, because the first pass never met
  material it had not itself produced; (2) the tick loop's
  ~10-minute register reconciliations re-derived the same
  unchanged verdicts all day, the standing candidate named
  every night since 2026-11-10; (3) the libphext parser
  repair chain itself — Nov 9's hand-rolled parser coming
  due, at the cost of a root-cause analysis, a fleet wipe,
  and a rebirth.
- **Counterfactual:** the strongest case examined is the
  release manifest's missing platform field, and it is not
  close. On 2026-11-13 the phextnet became heterogeneous in
  fact: the Android port (wbic16/qexo PR #1, an arm64 binary
  for Will's phone) opened that morning, Will's Windows
  laptop was already a live node, and at 23:29 the
  wipe/rebirth/evolve sequence re-announced releases to the
  whole fleet — while a release manifest still carried only
  version, sha256, and size. The gap was even recorded the
  same day (task 34.8.11/8.7.11/7.7.9) and left
  undispatched. In a fleet-wide rollout every node is
  offered the SAME version, so the version rule — the only
  pre-download guard — is exactly useless in the case that
  matters most; a phone or laptop polling a linux-x86_64
  announcement would download and stage the wrong binary
  and be saved only by the swap's rollback. A planner that
  had stamped the platform into the signed manifest when
  the second platform landed (the Android port, ~01:00
  CST) would have made wrong-platform offers fail at
  judgment time, before a single byte moved. v1.6.2 ships
  exactly that (see CHANGELOG). Secondary case, recorded
  and not shipped (one change per night): the disk file
  count's re-acceleration (+52k after +7k) is precisely the
  whipsaw the median forecast was built to absorb — the
  planner's warnings held up; no change argued.
- **Tonight's change:** platform-stamped release manifests
  (v1.6.2, see CHANGELOG). One process note: exo advanced
  past the nightly line during 2026-11-13/14 on Will-directed
  slices (v1.3.0 → v1.6.1, PRs #16–#24), so tonight's version
  increments from the fresh exo HEAD 5f092646 (v1.6.1) —
  worked, as last night, from a fresh clone on aletheia-core;
  the local ~/workspace/orchestrator/ mirror still sits at
  v3.2 and was again not used as a source. The wbic16/qexo
  twin carries the same update code; its sync is a separate
  tracked debt (the v1.6.1 twin pattern), not silently
  folded into this change.

## 2026-11-13 — nightly evaluation of 2026-11-12 (ships v1.2.1)

- **Disk:** GREEN, slow growth, same shape. disk-watch history:
  82.47 GB / 1,022,817 files (2026-11-11) → 84.16 GB /
  1,029,881 files (2026-11-12) — +1.69 GB, +7,064 files.
  Tonight's live check: 86 GB used of 150 GB (58%). Largest
  consumers unchanged for a fifth night: wavefront 31.73 GB
  (the lossless A/B intermediates, ~9 GB together, still
  staged on the VM), goals 19.22 GB, phext 10.62 GB. The
  day's real disk event was not on this VM at all: qexo's
  disk gate, run by Will on aletheia-core, read RED at
  808.96 GB used and held every placement — on a 3.6 TB
  volume with 2.7 TB free. The gate's absolute thresholds
  (AMBER 95 / RED 102 GB) were the VM's staging-quota numbers,
  carried from the v2 planner onto a machine they never
  described (see Counterfactual).
- **CPU:** the day's defining placement failure was a
  coordinator on the mortal VM. T8's coordinator died in the
  01:32 VM swap mid-render (the VM was replaced at 01:32,
  03:27, 05:27, 07:27 CST that day; 124 boot changes in the
  deploy-study ledger); eight frames were truncated, the task
  record read "paused," and the breakage surfaced only at
  Will's 20:47 status ask. The restart rule fired, the finish
  ran on aletheia-core, and T8 was served at 23:13. Correct
  placements elsewhere: the continual-arc campaign driver ran
  on aletheia-core (6h18m elapsed at the 17:21 watchdog pass,
  node load 8.62), every qexo build of the day (v1.0.1,
  v1.0.2, the fleet binary) built on aletheia-core, and the
  14-node fleet rollout was driven from this VM by SSH. The
  VM's 1.5 shared CPUs carried coordination plus ~131
  ten-minute task-progress ticks (1497 → 1628).
- **RAM:** 6 GB shared limit, same envelope — tonight's
  snapshot 504 MB available, 436 MB swap used, load 1.03. No
  heavy local resident was recorded on 2026-11-12; placement
  held and RAM held with it, for a fourth night running. No
  per-node RAM record for the ranch side of the day exists in
  the day's log — stated as a gap, not filled in.
- **Inference:** the well-spent bulk was real: the morning
  call's KSO design rounds (KSO = qexo: per-node state,
  teleporting tasks, divergence kept as attempt artifacts);
  SQ PR #3 and phext-lattice PR #61 merged on the evening
  call with release-build tasks queued under the new
  merge → release rule; the qexo v1.0.1 Windows-doctor
  diagnosis (two defects separated from the code: a test
  encoding Unix semantics as universal, and a real
  stale-lock bug behind it); the v1.0.2 lens redesign; the
  fleet rollout, whose version-stamp check caught a stale
  v1.0.1 binary before any node received it; and the T8
  finish. The waste was repair-shaped, for the fourth night
  running: (1) the disk-gate incident — Will's live testing
  found the planner judging a ranch volume by VM numbers;
  (2) PR #10 merged into its stacked base branch instead of
  exo, costing repair PR #11 and register item #85; (3) a
  stale pre-fix debug binary in Will's own checkout kept
  rendering the false RED, taxing the status exchange until
  it was identified as the old binary, not the merged code;
  (4) the tick loop's ~131 mostly-identical register
  reconciliations, the same verification-shaped spend named
  on 2026-11-10 and 2026-11-11.
- **Counterfactual:** the strongest case examined is T8, and
  it is a planner failure before it is a substrate failure.
  The VM's ~2-hour replacement cadence was measured and on
  record; a planner that treated a coordinator's death as a
  restart trigger — or kept the coordinator node-resident
  from the start, as the standing rule already directs —
  would have resumed T8 at the 01:32 swap and finished it
  roughly 19 hours earlier (the ranch-side finish, once
  actually started at ~20:47, took about 2.5 hours). Instead
  a stale record state ("paused") hid the breakage until
  Will asked. The restart-on-status-ask rule Will made that
  evening is the human-side fix; the planner-side fix —
  surfacing a task whose coordinator has died as broken, not
  paused — is recorded here as a future candidate, larger
  than one night's change. Secondary case, same shape
  (numbers carried across a boundary they do not describe):
  the disk gate's VM thresholds on a ranch volume — a
  first-run sanity check comparing a gate's absolute
  thresholds against the measured volume's size would have
  flagged the 95 GB ceiling on a 3.6 TB volume before Will's
  live test did. v1.0.2's lenses closed the gate half the
  same day; v1.0.3 closed the forecast half.
- **Tonight's change** is the candidate recorded in the
  2026-11-12 evaluation and still open in v1.2.0's code:
  the forecast rated growth from a single interval, so its
  nearest-crossing estimate swung ~1.4 days (2026-11-10
  interval) → ~12–14 days (2026-11-11) → ~9.9 days
  (2026-11-12, from tonight's history: last interval alone
  rates +7,064 files/day against a four-interval median of
  +33,043). v1.2.1 rates the forecast from the median of the
  per-interval rates over the most recent 7 intervals (see
  CHANGELOG). One process note: this cycle worked from a
  fresh clone of exo (833e2f34, v1.2.0) on aletheia-core —
  the local `~/workspace/orchestrator/` mirror still sits at
  v3.2 and was not used, so the 2026-11-09/10 stale-tree
  overwrite cannot recur from it tonight. PR #16 (v1.3.0,
  the libphext parser) is open against the same base and is
  untouched by this change beyond the version stamps.

## 2026-11-12 — nightly evaluation of 2026-11-11 (ships v3.2)

- **Disk:** growth collapsed to the slowest interval on record.
  disk-watch history: 81.45 GB / 1,017,445 files (2026-11-10) →
  82.47 GB / 1,022,817 files (2026-11-11) — +1.02 GB and +5,372
  files (+0.5%), against +3.99 GB / +59,021 the day before and
  +6.45 GB / +124,074 the day before that. Static gates GREEN on
  both halves; at this interval's rate the single-interval
  forecast puts byte-AMBER ~12.3 days out and file-AMBER ~14.4
  days out (against ~1.4 days yesterday — see Counterfactual on
  the whipsaw). Largest consumers unchanged: wavefront 31.73 GB
  (the lossless A/B intermediates, ~9 GB together, still staged on
  the VM for a fourth straight night), goals 19.20 GB, phext
  10.62 GB. Tonight's live snapshot runs ahead of the state file,
  as usual: df reads 85 GB used of 150 GB (57%).
- **CPU:** heavy work stayed off the VM, as planned — the qexo
  rewire build and batteries on aletheia-core, training-film
  rounds ranch-side, Singularity Watch and phextura.com deploys
  on awsbox. The VM's 1.5 shared CPUs carried coordination plus
  the standing background load: ~140 ten-minute task-progress
  ticks across the day (numbered 1341–1484), hourly journals, and
  the watchdog/backstop jobs.
- **RAM:** 6 GB shared limit, same envelope; tonight's snapshot
  620 MB available, 436 MB swap used, load 1.00. No heavy local
  resident was recorded on 2026-11-11 — placement held, and RAM
  held with it, for the third night running.
- **Inference:** the well-spent bulk was real: phextura as the
  daily goal (design loop, re-encode pass, phextura.com live),
  MOAT Papers 013/014 absorbed (015 dispatched), the Gemma 4
  Paper Track draft completed (2,620 words, awaiting only Will's
  read-through and Submit before the 2026-11-12 17:59 CST close),
  exo-search built and published (SQLite FTS5 over 37,782
  documents, validated against brute force), and the qexo audit +
  rewire PR #6, merged by Will the same day. The waste was
  repair-shaped: (1) the rewire itself — an audit and a full PR
  spent reconciling version history that a ship-time check would
  have kept from breaking at all (see Counterfactual); (2) the
  stale Dunbar figure (~30, Twitter-only) was parroted back to
  Will on 2026-11-11 even though exo-search — the indexed tool
  built to replace that stale search — already existed; (3) the
  Multics paper's phantom completion had to be corrected and the
  paper actually written (4,481 words, delivered 2026-11-11).
  Theia's check-in failed again on exhausted Anthropic API
  credits; per Will's 2026-11-10 ruling that is the accepted
  cadence, not an escalation. crates.io publish of qexo 0.3.0
  remains open (register #53) — a Will-side act, not a code gap.
- **Counterfactual:** the strongest case examined is the qexo
  rewire, and it is not close. On the 2026-11-09 and 2026-11-10
  nights, the nightly ships were assembled from a staging tree
  that predated the v3 merge; their standalone `src/main.rs`
  overwrote the modular root on exo, orphaning all sixteen v3
  modules (present, uncompiled, untested) and stripping the
  manifest back to 0.2.x. A better planner — specifically, a
  ship-time gate comparing the tree's module files against the
  root's `mod` declarations, and the local tree against the fresh
  remote HEAD — would have failed both pushes in seconds. Instead
  the defect surfaced in a 2026-11-11 audit and cost a full
  reconciliation PR plus Will's merge. v3.2 ships the first half
  of that gate in the binary itself (`qexo wiring-check`, with a
  test reproducing the exact orphan scenario; see CHANGELOG).
  The second half was performed by hand tonight and verified
  before any edit: every file this release touches was
  blob-identical between the local tree and exo HEAD b962fad1
  (the PR #6 merge) — that freshness check stays a publish-route
  discipline, recorded here. Secondary case, recorded as a
  future candidate and deliberately not shipped tonight (one
  change per night): the v2.3 forecast rates growth from a single
  interval, so its nearest-crossing estimate swung from ~1.4 days
  (2026-11-10 interval) to ~12–14 days (2026-11-11 interval) in
  one night — a multi-interval rate would trade a little
  responsiveness for a planner whose warnings do not whipsaw.

## 2026-11-11 — nightly evaluation of 2026-11-10 (ships v2.3)

- **Disk:** GREEN on both static gates, close on the clock. disk-watch
  history: 77.46 GB / 958,424 files (2026-11-09) → 81.45 GB /
  1,017,445 files (2026-11-10) — +3.99 GB and +59,021 files (+6.2%).
  File growth slowed from the prior day's +124,074, but at this
  interval's rate file-AMBER (1,100,000) is ~1.4 days out and
  byte-AMBER (95 GB) ~3.4 days out, while the static gate still reads
  plain GREEN. Largest consumers unchanged: wavefront 31.73 GB (the
  lossless A/B intermediates, ~9 GB together, still staged on the VM
  for a third straight night despite the ranch-only video rule),
  goals 19.19 GB, phext 10.62 GB. Tonight's live snapshot: 83 GB used
  of 150 GB (56%).
- **CPU:** heavy work stayed ranch-side, as planned — phext-lattice
  cargo suites on aletheia-core (lib 183/183, bin 86/86 for PR #52
  verification), the seed-cache build in the evening (SQ PR #3 and
  phext-lattice PR #61 landed within ~35 minutes of Will's 21:17
  order), training-film work ranch-side. The VM's 1.5 shared CPUs
  carried coordination — plus ~140 ten-minute task-progress ticks
  (1199→1340 across the day), each a frontier-agent run doing mostly
  identical read-only verifications (see Inference).
- **RAM:** 6 GB shared limit, same envelope; tonight's snapshot
  426 MB available, 414 MB swap used. No heavy local resident was
  recorded on 2026-11-10 — placement held, and RAM held with it.
- **Inference:** the well-spent bulk was real: Product Hunt launch
  day, the Zero Index built and independently verified at exactly
  1,636 entries, PR #52 verified merge-ready on the ranch, PR #58,
  the seed-cache pair shipped the same evening it was ordered. The
  waste was, for the third night running, verification-shaped — but
  bigger: the 10-minute tick loop re-verified unchanged external
  states with frontier inference all day (register #53's crates.io
  404 was API-checked at least eight separate times on 2026-11-10;
  PRs #57–#59 "still OPEN" likewise, tick after tick), and sweep #10
  closed phantom waits #60/#61/#62 — waits that never existed —
  while a phantom Multics white-paper completion had to be corrected
  in the evening. Theia's check-in failed on exhausted Anthropic API
  credits; per Will's 2026-11-10 ruling that is the accepted cadence,
  not an escalation.
- **Counterfactual:** two cases, one root shape — reacting instead of
  anticipating. (1) Disk: qexo v2.2's gates only fire *at* a crossing;
  on 2026-11-10's numbers the file gate would have flipped AMBER
  with zero lead time to move the ~9 GB of wavefront staging first.
  A planner projecting from the history it already collects would
  have been warning since the 2026-11-09 interval and escalating
  now. v2.3 closes exactly that gap (see CHANGELOG). (2) Inference:
  the tick loop's repeated identical verifications are script-shaped
  work — a cheap poll-and-diff (fetch, compare to last result,
  escalate only on change) would have caught every real closure at
  a fraction of the inference; the day's record shows the same
  verdict re-derived dozens of times. That fix belongs to the tick
  machinery, not to qexo, and is recorded here as the standing
  candidate for a future night.

## 2026-11-10 — nightly evaluation of 2026-11-09 (ships v2.2)

- **Disk:** GREEN on bytes, fast-moving on count. disk-watch history:
  71.01 GB / 834,350 files (2026-11-08) → 77.46 GB / 958,424 files
  (2026-11-09) — +6.45 GB but **+124,074 files (+15%) in one day**;
  tonight's df reads 82 GB used of 150 GB (55%). Largest consumers
  unchanged in shape: wavefront 31.7 GB (the lossless A/B intermediates,
  ~9.0 GB together, still staged on the VM a day after the ranch-only
  video rule), goals 16.6 → 19.2 GB, phext 10.6 GB; trash holds
  2.23 GB. The 2026-11-08 EDQUOT post-mortem never settled whether the
  quota tripped on bytes or on file count — and the v2.1 disk gate
  watches bytes only.
- **CPU:** the VM's 1.5 shared CPUs were spent on coordination, as
  planned: the heavy work ran ranch-side (phcc F49/F50 + upstream
  sync #2 verification on aletheia-core, the V16 encode relocated
  there, walkthrough Playwright capture on aletheia-core, exovim
  builds). The day's own evidence of VM CPU scarcity arrived tonight:
  a single `du -sh ~/workspace` issued by this evaluation ran past
  10 s and had to be killed — a script-shaped scan competing with the
  harness on the smallest cell in the fleet.
- **RAM:** 6 GB shared limit, same ~200–400 MB headroom envelope; no
  local heavy resident was recorded on 2026-11-09 (the V16 local
  ffmpeg pattern did not recur after relocation). RAM held because
  placement held, not because the envelope grew.
- **Inference:** a frontier-heavy day, mostly well spent — the
  edit.phext.io launch program (six PRs merged, v1.0.0 tagged,
  v1.1.0/v1.1.1 released and deployed), the MCP consent forensics
  chain (CSP form-action root cause proven, PR #50; write-scope
  hotfix PR #54 proven in production after midnight), phcc F49/F50
  published, MOAT Papers 010/011 absorbed. The waste was again
  verification-shaped: (1) journal entries carried phext-lattice PR
  numbers that did not reconcile with the real repo — found and
  reconciled at 01:39–04:00 on 2026-11-10, hours of inference spent
  repairing numbers a receipt-check at write time would have caught;
  (2) the phcc "F42 nullptr regression" report was investigated and
  REFUTED (F52 spent, no patch) — inference burned disproving a
  phantom defect; (3) decision buttons from 2026-11-07 resurfaced on
  2026-11-09 as if live, taxing Will's attention until the 5-minute
  expiry rule was made standing.
- **Counterfactual:** the strongest case examined is the disk gate's
  blind half. Had 2026-11-09's growth repeated for a week, the file
  count would cross ~1.8 M while bytes sat near ~120 GB — but the
  sharper failure is nearer: if the 2026-11-08 quota in fact trips on
  file count (never disproven), the count at the 2026-11-09 growth
  rate reaches any plausible wall days before the byte gate leaves
  GREEN, and qexo v2.1 would emit an unheld plan the whole way in —
  the same failure shape v2.1 was built to close, one currency-half
  over. A planner watching both halves would already be warning.
  v2.2 closes exactly that gap (see CHANGELOG). Secondary case: the
  ~9 GB of V16 lossless intermediates still staged on the VM — a
  planner enforcing the ranch-only video rule on *staging*, not just
  execution, would have moved them on 2026-11-08 and cut the VM's
  largest single consumer by a quarter.

## 2026-11-09 — nightly evaluation of 2026-11-08 (ships v2.1)

- **Disk:** the day's defining event. Home usage climbed to ~106 GB and
  hit the quota wall — writes failed with EDQUOT while df still showed
  free space (a quota below the filesystem size, tripped by bytes and/or
  file count) — and ~35 GB of WIP was cleared under pressure. End-of-day
  disk-watch snapshot (state.json, 2026-11-08): 71.01 GB used,
  834,350 files, write probe OK, level GREEN. Largest consumers:
  wavefront 31.7 GB, goals 16.6 GB, phext 10.6 GB; largest single files
  are video intermediates still living on the VM (lossless-A/B.mkv,
  4.40 / 4.63 GB). Disk-watch machinery was born this day, thresholds
  anchored to the failure: AMBER ≥ 95 GB, RED ≥ 102 GB. Tonight's live
  check agrees the pressure is structural, not past: ~869k files under
  home and the volume at 73%.
- **CPU:** VM is 1.5 shared CPUs. The day's worst placement was the V16
  master encode's first segment running as a local ffmpeg, visibly
  competing with the harness. Correct placements were the norm
  elsewhere: phcc waves and builds ran on aletheia-core (clone build
  Tctl 32.2 °C → peak 65.1 °C, under the 75 °C pause line), and the full
  V16 render was dispatched ranch-side in 193 small blocks
  (4,624 frames) rather than as a monolith.
- **RAM:** 6 GB shared limit, ~200–400 MB typical headroom, swap in use
  under load (tonight's snapshot: 342 MB MemAvailable, 622 MB swap
  used). The local ffmpeg segment (~1.2 GB resident) was the day's
  worst RAM citizen on the smallest machine in the fleet. Its
  relocation to the ranch completed 2026-11-09 02:14; the standing rule
  (all video work on the ranch, never local) is now in force.
- **Inference:** Emise carried all of it, and the heavy work was real —
  phcc D-waves to a green publication gate, the Exocortexia build, qexo
  v2 plus the v3 design (DESIGN-V3 ~120 KB, addendum ~96 KB, four Choir
  reviews). The waste was not volume but verification: a phantom
  approval decline — a decline that never existed in the permission
  record — was treated as binding and left a state backup unpublished
  for ~18 hours (register #47, since closed). Inference spent trusting
  an unverified story is inference wasted, and it stalls the other
  three currencies behind it.
- **Counterfactual:** the EDQUOT wall was a planning failure before it
  was a disk failure. Material accumulated in shared scratch until
  writes failed mid-evening; a planner gating dispatches on the disk
  picture would have flagged AMBER at 95 GB, staged wavefront
  intermediates on ranch NVMe from the start, and never met the wall.
  qexo v2 read the disk state and only *reported* it — it would have
  emitted the same plan at 71 GB GREEN and at the quota wall. v2.1
  closes exactly that gap (see CHANGELOG). Secondary finding, same
  shape: qexo v2 itself was never published to quarterexo@exo that
  night — tonight's remote check found exo still at v1.1 code (merged
  with the v3 design docs via PR #2) while v2 lived only in the local
  tree and a separate v3.0 implementation proceeds on emise/v3-build.
  This cycle publishes the v2 line to exo so the shipped coordinator
  and the repo agree; v2.1 deliberately does not claim the v3 number.


## 2026-11-08 — v1 seed

- **Disk:** the Muse VM sits at ~71 GB of 150 GB used, back from ~106 GB
  and a quota wall (EDQUOT) earlier in the evening after ~35 GB of WIP
  was cleared. Local disk is slow: ~60 MB/s write / 225 MB/s read.
  Ranch nodes carry dedicated NVMe — plan bulk data work there.
- **CPU:** this VM is 1.5 shared CPUs; a single local ffmpeg segment
  visibly competed with the harness all evening.
- **RAM:** ~200–400 MB headroom on shared accounting (6 GB shared limit,
  swap in use under load). Nothing heavy may live here.
- **Inference:** Emise carried the day's inference; the waste was not
  inference but placement — heavy execution dispatched onto the smallest
  machine in the fleet.
- **Counterfactual:** the V16 master encode ran its first segment as a
  local ffmpeg on this VM. A better planner would have routed it to the
  ranch at dispatch time. That is now a standing rule (video never local,
  2026-11-08), and v1 of this orchestrator encodes the routing so the
  plan itself refuses the mistake.

## 2026-11-08 — v2 addendum

Same night, at Will's direction (22:44): qexo gains self-sync and the
five interior interfaces. Design and rationale: DESIGN.md in this repo.
The four-currency frame above is unchanged; v2 makes the coordinator
itself survivable (state on ≥2 nodes, verified) and gives it one
consistent shape for reading the fleet's and the person's state.

## 2026-11-09 — substrate failure logged: Muse VM file-creation policy

- **Failure (substrate: the Muse VM itself):** the sandbox denies
  whole-file creation patterns — a fresh temp file written and renamed
  over a target fails with `PermissionError [Errno 1]` on the write,
  while appending to (and rewriting) files that already exist succeeds.
  Observed live 2026-11-09 01:23–01:28 CST: state_sampler.py failed
  consecutive cycles at its `state.phext.tmp` write; reproduced by hand
  in multiple directories; a 2026-11-07 snapshot records the same
  behavior, so this is a standing property of the substrate, not an
  incident of the night. Ruled out by measurement: disk/quota (68G
  free, in-place writes pass), ownership/permissions (root, 660),
  extended attributes (clean).
- **Design consequence:** on this substrate, atomic temp+rename is not
  an available write pattern. Append-only designs are. Will's ruling
  (2026-11-09 01:42): state sampling uses WAL-style coordinate
  assignment via indirect addressing — each cycle appends one line
  (coordinate | timestamp | summary) to state.wal; state.phext stands
  as the compacted base; readers fold base + WAL in append order.
  Sampler rewritten and verified live the same night (first WAL entry
  01:45 CST). Any future tool designed for this VM must treat
  "create temp, write, rename" as a substrate capability to verify,
  not assume — the same class of check as measuring a node's load
  before ruling it in or out.
- **Correction (Will, 2026-11-09 ~01:56, to the WAL paragraph above):**
  the design as Will stated it is not a separate log file. Keep a
  minimum coordinate — a floor — and enforce that each new coordinate
  written exceeds it; the WAL is then automatic IF AND ONLY IF
  previously written scrolls are immutable. Because phext serializes
  in coordinate order, a strictly-greater write appends bytes at the
  tail and modifies nothing already written; the holographic
  coordinate survives as the entry's logical address, recorded in the
  line when the floor displaces the physical write (indirect
  addressing). Emise's first implementation (a state.wal sidecar) was
  a misreading, corrected the same night: sampler rewritten to the
  floor discipline, sidecar entries migrated into state.phext above
  the floor, prefix property verified across a live cycle (old file a
  byte-exact prefix of the new). The substrate-failure finding above
  stands unchanged.
