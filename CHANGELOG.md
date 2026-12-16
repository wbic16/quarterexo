## v1.9.11 — 2026-12-16 (the bars gain a cached verdict)

Motivating finding — the 2026-12-15 evaluation of
2026-12-15 (EVALUATIONS.md, 2026-12-16 section): the
Softmax v82 candidate's bars were re-verified live, in
full, at least eight times in one day (EE 4791, 4796,
4800, 4804, 4808, 4813, 4817, 4821) — the identical
verdict every time (validation PASS; identity FAIL, TLM
0eba3da3 vs NOTLM b841a5c3 on complete 5,000-game sets;
census stall=1, rule0a=79, rule0b=10; exactness PASS;
paired 49/46), the ship held solely on the identity
leg, while the one act that could move the hold — the
game-by-game diagnosis of the two identity sets — had
not been run. hub_health (v1.9.6) caches the hub's
verdict, egress_health (v1.9.8) the path's,
capture_verdict (v1.9.10) a capture's; a bars verdict
had no cache, so its cost was paid per cycle and its
owed diagnosis stayed unnamed.

What v1.9.11 does (one change: the bars-verdict cache):

- New `BarsVerdict` value in plan.rs: the verdict word
  ("held" / "passed"), the candidate, the leg the
  verdict turns on, the evidence detail (one line,
  semicolon-separated — the config value is
  comma-separated), the epoch day the bars were run,
  and the probe that produced the verdict.
  `parse_bars_verdict` reads the `bars verdict` config
  value (comma-separated key=value, the parse_hub_health
  discipline): a record with no verdict or no candidate
  parses to None — no cached verdict, never invented.
- `bars_verdict_line` renders the plan's bars line: a
  held verdict reads HELD on its leg — read the cached
  verdict, do not re-run the bars per cycle; the owed
  act is the diagnosis of the holding leg, not another
  verification. A passed verdict stands plain. No
  verdict degrades to "unavailable" with the
  run-once-cache-thereafter instruction.
- The verdict is carried in GateInputs, the human plan
  ("bars verdict:" beside "capture verdict:"), and the
  plan record via a `bars verdict` config value,
  exactly as capture_verdict rode in v1.9.10.
- Tests: parse full/absent/no-verdict/no-candidate;
  the real 2026-12-15 v82 verdict reads the cache and
  names the identity diagnosis; passed stands plain;
  the plan carries and renders the line. Cargo 1.9.10
  → 1.9.11; VERSION v1.9.11 (PLAN_VERSION follows
  Cargo).


## v1.9.10 — 2026-12-14 (the bounded capture gains a cached verdict)

Motivating finding — the nightly evaluations of 2026-12-11,
2026-12-12, and 2026-12-13: every Lumora wake re-diagnosed
the same run-scoped Jenkins capture class from scratch
(nf-run-b356–b374 on 2026-12-11, ~10 diagnoses; b394/b396/
b397 on 2026-12-12, b397 twice; nf-run-b416 on 2026-12-13
at EE 4516), each diagnosis concluding the same verdict —
bounded, owned, self-terminating inside the 1,800 s
survivor cap. hub_health (v1.9.6) caches the hub's verdict
and egress_health (v1.9.8) the path's; a capture class had
neither a verdict nor an expiry, so its cost was paid per
wake in frontier inference. This change was designed in
the 2026-12-13 evaluation (EE 4370); that night's ship
failed on an execution-risk gate in the detached session,
recorded plainly in EVALUATIONS.md, and v1.9.10 ships
tonight instead — one night late, named as such.

What v1.9.10 does (one change: the capture-verdict cache):

- New `CaptureVerdict` value in plan.rs: the verdict word
  ("accounted", "expired", "unknown"), the run-scoped
  capture tag, the capture's age in seconds at the last
  diagnosis, its bound in seconds, and the probe that
  produced the verdict. `parse_capture_verdict` reads the
  `capture verdict` config value (comma-separated
  key=value, the parse_hub_health discipline): a record
  with no verdict or no tag parses to None — no cached
  verdict, never invented; bound_s defaults to the
  1,800 s survivor cap.
- `capture_verdict_line` renders the plan's capture line:
  an accounted verdict inside its bound reads as accounted
  — read the cached verdict, do not re-diagnose this
  capture; an accounted verdict past its bound, or an
  expired verdict, reads EXPIRED — the capture has
  outlived its bound, treat it as a new incident and name
  its spawner; no verdict degrades to "unavailable" with
  the diagnose-once-cache-thereafter instruction.
- The verdict is carried in GateInputs, the human plan
  ("capture verdict:" beside "scheduler load:"), and the
  plan record via a `capture verdict` config value,
  exactly as egress_health rode in v1.9.8.
- Tests: parse full/absent/no-verdict/no-tag plus the
  bound default; accounted-inside-bound reads the cache;
  past-bound and expired verdicts read EXPIRED; the plan
  carries and renders the line. Cargo 1.9.9 → 1.9.10;
  VERSION v1.9.10 (PLAN_VERSION follows Cargo).

## v1.9.9 — 2026-12-12 (the scheduler gains a census and lines)

Motivating finding — the 2026-12-10 scheduler thinning and
the 2026-12-11 evaluation: the hatch scheduler had grown to
~110 enabled jobs with no gate on it; on 2026-12-10 the VM
ran load 4.64 on 4 cores and Will ordered the scheduler
thinned and staggered by hand. The 2026-12-11 evaluation
named the missing instrument: the scheduler is a
CPU/inference currency, and nothing read its balance. The
disk gate judges bytes and files, hub_health (v1.9.6) and
egress_health (v1.9.8) cache their verdicts; the scheduler
had no census and no lines, so its cost was discovered per
incident.

What v1.9.9 does (one change: the scheduler-load gate):

- New `SchedulerLoad` value in plan.rs: the enabled-job
  count, the worst-minute cadence pile-up, the epoch day of
  the census, and who counted. `parse_scheduler_load` reads
  the `scheduler load` config value (comma-separated
  key=value, the parse_hub_health discipline): a record
  with no job count parses to None — no census, never
  invented; a census of zero jobs is a real census.
- `scheduler_load_line` renders the plan's scheduler line
  with the disk gate's AMBER/RED discipline: the worse of
  the two lenses (jobs, pile-up) names the level, judged
  against GateConfig's scheduler thresholds (defaults:
  AMBER at 60 jobs or a 4-job minute, RED at 100 jobs or an
  8-job minute — the ~110-job state of 2026-12-10 reads
  RED; all four are config keys). AMBER names the
  staggering duty; RED names the stop — no new jobs until
  a thinning pass retires or staggers the pile-up. No
  census degrades to "unavailable" with the
  count-once-cache-thereafter instruction.
- The census is carried in GateInputs, the human plan
  ("scheduler load:" beside "egress health:"), and the
  plan record via a `scheduler load` config value,
  exactly as egress_health rode in v1.9.8.

## v1.9.8 — 2026-12-09 (the egress path gains a cached verdict)

Motivating finding — the 2026-12-09 evaluation of 2026-12-08
(EVALUATIONS.md, 2026-12-09 section): the VM's egress proxy
failed from ~16:53 to ~18:29 CST — raw CONNECT attempts
returned zero bytes while the listener still accepted TCP —
and twelve straight failed ranch-path checks each re-derived
the same dead transport, while dependent work (hop-500
staging, the meter sync, mail) discovered the outage
independently. hub_health (v1.9.6) caches a verdict for the
hub, and the disk gates cache theirs; the VM→ranch path
itself had no cached verdict.

What v1.9.8 does (one change: the egress path gains a verdict):

- New `EgressHealth` value in plan.rs, mirroring `HubHealth`:
  verdict word ("ok" / "degraded" / "down"), the epoch day of
  the check, the consecutive-failure streak, and the probe
  that produced it. `parse_egress_health` reads the
  `egress health` config value (comma-separated key=value,
  the parse_hub_health discipline): a record with no verdict
  parses to None — no cached verdict, never invented.
- `egress_health_line` renders the plan's egress line: "ok"
  stands plain with its age; "degraded" names the retry
  discipline (once per epoch boundary, read the cache
  between retries); "down" names the action at once — stop
  re-probing, retry once per epoch boundary, hold
  ranch-dependent dispatches until the cached verdict is
  refreshed. No cached verdict degrades to "unavailable"
  with the probe-once-cache-thereafter instruction.
- The verdict rides the same three surfaces as hub_health:
  `GateInputs.egress_health` in, `PlanData.egress_health`
  through compute(), a `  egress health:` line in the human
  plan, and an `egress health` field in the plan record
  (core.rs, beside `hub health`).
- Tests: parse full/absent, the down line naming the retry
  discipline and the hold, ok/degraded lines carrying no
  hold, and the plan carrying the line end to end (render +
  the no-verdict degradation). Cargo version 1.9.7 → 1.9.8;
  VERSION v1.9.8; PLAN_VERSION follows the manifest. No
  other behavior changes.


## v1.9.7 — 2026-12-08 (the forecast names a growth spike)

Motivating finding — the 2026-12-08 evaluation of 2026-12-07
(EVALUATIONS.md, 2026-12-08 section): disk-watch recorded
+35,769 files in one interval (97.82 GB / 1,365,803 files →
99.56 GB / 1,401,572 files), ~2.7× the recent rate, taking the
count to 101,572 past file-RED — while the forecast, rating
the median of the recent intervals by design (v1.2.1), barely
moved. The median is the right rate for crossing projections
and the wrong instrument for noticing a spike: the plan said
the same thing the day before the spike and the day after.

What v1.9.7 does (one change: the forecast detects spikes):

- `forecast_gate` now also compares the latest interval's
  rates against the median of the prior intervals in its
  window (the baseline). A lens spikes when its latest rate
  reaches `GROWTH_SPIKE_MULTIPLE` (2.5×) of its baseline AND
  clears an absolute floor — `GROWTH_SPIKE_MIN_FILES_PER_DAY`
  (20,000 files/day) or `GROWTH_SPIKE_MIN_GB_PER_DAY`
  (5 GB/day) — so a tiny baseline cannot manufacture a spike
  out of noise, and a flat baseline still lets a real jump
  over the floor flag.
- The Forecast carries the result as a `growth_spike` value
  (the latest and baseline rates per lens, the lenses that
  spiked, and the largest multiple). `plan::compute` renders
  it as a `growth_spike` line in PlanData, the human plan's
  forecast line names the spike, its size, and its multiple,
  and the plan record carries a `growth spike` field beside
  `hub health`.
- The median still rates every crossing projection,
  unchanged: the spike is reported beside the projections,
  never folded into them, so a one-day spike cannot whipsaw
  the crossings the median was built to hold still (v1.2.1).
- Degradation stays honest: a history with fewer than two
  intervals has no baseline and reports no spike; a missing
  or single-row history still degrades the whole forecast
  to unavailable — never invented.
- Tests: the real 2026-12-06 → 2026-12-07 series flags a
  file spike at 2.7× (and renders it in the plan), a steady
  series stays unflagged, a byte spike over its floor
  flags, a large multiple under the absolute floor does
  not, a two-observation history reports no spike, and a
  single-row history stays unavailable.
- Version: Cargo 1.9.6 → 1.9.7; VERSION v1.9.7 (PLAN_VERSION
  derives from Cargo). No other behavior changes.
- Build placement: the hub was over its load/thermal gate
  tonight (load 15.32, Tctl 88.1 °C), so this version was
  built and tested on rock-mountain (load 1.13, Tctl
  36.1 °C). Checks: see the EVALUATIONS.md 2026-12-08
  section's ship record in the nightly register.

## v1.9.6 — 2026-12-07 (the plan carries a cached hub-health verdict)

Motivating finding — the 2026-12-07 evaluation of 2026-12-06
(EVALUATIONS.md, 2026-12-07 section): the Claude Prompt Router
re-probed the same degraded scroll-central → hub relay all day
(two 50 s timeouts per leg, run after run), re-deriving
UNVERIFIED for the hub, the loadwatch register, and the
inklings — the cached hub-health verdict gap named in the
2026-12-03, 12-04, and 12-05 evaluations and left unshipped
each night. Every consumer re-diagnosed a known transport
state at full probe cost instead of reading one cached,
stamped verdict.

What v1.9.6 does (one change: the plan carries the verdict):

- New `plan::HubHealth` value + `plan::parse_hub_health`: the
  node's config may carry a `hub health` value as
  comma-separated `key=value` pairs (`verdict=dark, day=20783,
  dark_streak=2, probe=fleet-ssh`). A record with no verdict
  parses to None — the plan then says so, and invents nothing.
- GateInputs gains `hub_health: Option<HubHealth>`; the core
  plan route reads it from the config record's `hub health`
  field, beside the existing `disk top` pattern (v1.9.4).
- `plan::compute` renders one `hub_health` line, carried in
  PlanData, the human plan, and the plan record: an alive
  verdict carries its check day, age, and probe path; a dark
  or unverified verdict escalates by name when its
  consecutive-dark streak reaches 2 or its age reaches a
  day — the escalation names the fallback read path (a
  direct ranch node or the awsbox relay) and directs
  consumers to read the cache rather than re-probe per
  sweep. A first dark check stands as the cached verdict
  until the next scheduled probe.
- Tests: parser (full record, missing verdict → None),
  escalation at streak 2, no-escalation on a first dark
  check, the no-cache line, and the plan-carries-it case.
- Version: Cargo 1.9.5 → 1.9.6; VERSION v1.9.6 (PLAN_VERSION
  derives from Cargo). No other behavior changes.
- Build placement: the hub was over its load/thermal gate
  tonight (load ~14.4, Tctl 85.9 °C), so this version was
  built and tested on rock-mountain (load 0.00, Tctl
  33.8 °C) from a fresh clone of exo HEAD 96006fc.


## v1.9.5 — 2026-12-06 (the plan fingerprints its inputs)

Motivating finding — the 2026-12-05 and 2026-12-06 nightly
evaluations (EVALUATIONS.md): ~143 task-progress ticks a day
re-verify an unchanged register end-to-end (parity 221=221,
mirror in sync, identical verdict every tick). The
poll-and-diff waste has been named in these evaluations for
~26 nights; last night's run prepared this change and left
it unshipped behind a gate stop. It ships tonight under
Will's standing approval for work inside wbic16/* clones
(2026-11-27).

What v1.9.5 does (one change: the plan carries a fingerprint
of its inputs):

- `PlanData` gains `input_fingerprint`: a SHA-256 hex digest
  computed in `plan::compute` over a canonical serialization
  of the plan's inputs — each task row (coordinate, title,
  request) in order, the current disk observation (day,
  used GB, file count, level, top consumers), and the full
  disk history series. The digest uses the crate's existing
  `hash` module (FIPS SHA-256, in-tree since v3) — zero new
  dependencies, zero unsafe.
- The fingerprint renders in the human plan
  (`input fingerprint: <hex>`) and is recorded in the plan
  record in core.rs beside the gate fields, so any consumer
  re-checking the world can compare one value against the
  last plan's and skip the full re-verification when it
  matches. A changed input — a task added or retitled, a
  new disk observation, a longer history — changes the
  fingerprint; host load/RAM snapshots are deliberately NOT
  fingerprinted (they move every run and would defeat the
  diff).
- Tests: stability (identical inputs → identical
  fingerprint, 64 lowercase hex), sensitivity to a task
  change, sensitivity to a disk-observation change, and the
  render carrying the fingerprint.
- Version: Cargo 1.9.4 → 1.9.5; VERSION v1.9.5 (PLAN_VERSION
  derives from Cargo, as since v1.7.2). No other behavior
  changes.

## v1.9.4 — 2026-12-04 (a RED gate carries its move)

Motivating finding — the 2026-12-03 evaluation of 2026-12-02
(EVALUATIONS.md): the forecast put the file-RED crossing
hours away; the plan emitted a colour, not a move — no
offload of the named consumers was planned or dispatched,
and the day crossed RED anyway (+18,611 files to
1,316,389). 2026-12-03 then spent a second day past RED
(+12,204 files, +5.74 GB; EVALUATIONS.md 2026-12-04
section). This change was prepared at EE 2304 and left
unshipped that night; it ships tonight.

What v1.9.4 does (one change: at RED, the plan names the
remediation):

- `DiskObs` gains `top`: the disk state's top consumers
  (name, GB). `parse_top_consumers` reads the node's
  `disk top` config value (comma-separated `name=GB` pairs
  from disk-watch); unparseable pairs are dropped, never
  guessed. `plan_cmd` wires it into the current observation.
- In `compute`, when the final disk gate is RED — the
  gate's own verdict or the FORECAST RED escalation — the
  plan gains `red_remediation`: the top consumers, largest
  first (up to 5), each flagged "offload candidate … move
  off <files root> to ranch storage before any new
  staging". With no consumer list in the state, exactly one
  gate-derived fallback move (prune/consolidate under the
  files root, move staging to ranch storage) — consumers
  are never invented. At every other gate state the list
  is empty.
- The human plan renders a `red remediation:` line at RED,
  and the plan record gains a `red remediation` field.
- Tests: RED-with-state using the 2026-12-02 numbers
  (1,316,389 files; goals 24.09 GB, cac-dist 13.47 GB —
  largest first, rendered), the no-consumer-list fallback
  (plus GREEN carries no remediation), and the
  `disk top` parser.
- Version: Cargo 1.9.3 → 1.9.4; VERSION v1.9.4 (the plan
  payload's version derives from the manifest, per v1.7.2).
  No other behavior changes.


## v1.9.3 — 2026-12-02 (sub-day horizons render in hours)

Motivating finding — the 2026-12-02 evaluation of 2026-12-01
(EVALUATIONS.md): file-RED is 2,222 files away with the last
interval growing +8,695 files/day — a ~0.26-day crossing —
and v1.9.2's second escalation, working exactly as designed,
renders that warning as "projected in 0.3 days". The unit
rounds the margin the HOLD exists to protect out of the
sentence: the morning reader cannot tell 0.3 days from a
leisurely figure at a glance, and the decision the warning
asks for is made in hours, not fractional days.

What v1.9.3 does (one change: the horizon's unit follows
its size):

- New `fmt_horizon` in src/plan.rs: a projected crossing
  under 1 day renders in whole hours ("~6 hours", rounded,
  minimum 1); a day or more keeps the "{:.1} days" figure.
- Both forecast escalations (FORECAST AMBER and FORECAST
  RED) render their horizon through it, and the forecast
  line renders sub-day crossings as "~N h".
- Tests: fmt_horizon boundary cases (0.04 d → ~1 hour,
  0.25 d → ~6 hours, 1.0 d → 1.0 days) plus tonight's exact
  scenario (AMBER at 1,297,778 files, +8,695/day) asserting
  the FORECAST RED action names "~6 hours" and never
  "0.3 days".
- Version: Cargo 1.9.2 → 1.9.3; VERSION v1.9.3 (the plan
  payload's version derives from the manifest, per v1.7.2).
  No other behavior changes.

## v1.9.2 — 2026-12-01 (the forecast learns the second escalation)

Motivating findings — the 2026-11-29, 2026-11-30, and
2026-12-01 evaluations (EVALUATIONS.md): the forecast gate
escalated only GREEN → FORECAST AMBER when a crossing was
≤3 days out. An AMBER gate whose RED crossing was ≤3 days
out — the fleet's exact position three nights running
(file-RED ~1.2 days away on 2026-11-29, ~2.3 days on
2026-11-30, ~0.6 days on 2026-12-01) — got no escalation:
the plan said AMBER while RED was already inside the
lead-time window the forecast exists to provide.

Ship note: designed 2026-11-29 (EE 1481) and confirmed
against live numbers two further nights; not shipped
three consecutive nights because the ranch ship route
was gated pending Will's approval. It ships now, on top
of v1.9.1 (parented on exo HEAD 6e00239, v1.9.0), under
Will's 2026-12-01 directive.

What v1.9.2 does (one change: the second escalation):

- `forecast_gate` now also reports the nearest RED
  crossing (`nearest_red_label` / `nearest_red_days`)
  across the same lenses it already projects — file,
  volume, quota. A RED level the current reading has
  already reached stays the gate's verdict, never a
  forecast (the days_to rule is unchanged).
- In `compute`, an AMBER disk gate whose nearest RED
  crossing is ≤3 days out escalates to RED with the
  action "FORECAST RED — <crossing> projected in <d>
  days at the last interval's growth rate; HOLD all
  new heavy placements, move staging before the
  crossing" — the RED state the planner already
  enforces (heavy rows HELD), now reachable by
  projection as well as by lens.
- Tests: a new case at the 2026-11-29 shape (file gate
  AMBER at 1,220,773, file RED ~1.2 days out) asserts
  the FORECAST RED escalation, with a slow-growth
  control (~7.9 days out) asserting no escalation; the
  filling-volume case, which pinned the pre-v1.9.2
  no-escalation behavior at a ~1.3-day RED crossing,
  now asserts the escalation it was designed to
  precede.
- Version: Cargo 1.9.1 → 1.9.2; VERSION v1.9.2. No gate
  thresholds or first-escalation behavior changes.

## v1.9.1 — 2026-11-28 (the file gate speaks file)

Motivating findings — the 2026-11-26, 2026-11-27, and
2026-11-28 evaluations (EVALUATIONS.md): the file count
crossed file-AMBER on 2026-11-25 (1,123,140 files) and
kept climbing — 1,154,646 (2026-11-26), then 1,220,773
(2026-11-27, +66,127 in one interval) — while bytes
stayed calm (80.34 GB, 14.66 GB under byte-AMBER) and
disk-watch's own level flipped to AMBER for the first
time. File-RED (1,300,000) is 79,227 files away, ~1.2
days at the last interval's rate. qexo's gate action
was one sentence for both halves — "no new staging
under <root>" — which directs byte remediation at a
file-count crossing. November proved the halves
independent: wavefront's bytes fell from 31.73 GB to
~9.69 GB while the file count kept climbing.

Ship note: this change was designed as v1.8.8 on
2026-11-26 but failed to ship two consecutive nights,
and the v1.9.0 tree (exo HEAD 6e00239) was verified
tonight to still carry the generic action. It ships
now as v1.9.1, parented on v1.9.0, unchanged in design.

What v1.9.1 does (one change: the action names the
firing half):

- In `evaluate_gate`, when the file half is strictly
  worse than the byte half, the AMBER action reads:
  "no new file-heavy staging under <root> — file
  count is the binding half: prune or consolidate
  file-heavy trees and keep heavy execution
  ranch-only until the file gate clears (<reason>)";
  the RED action reads: "HOLD all new heavy
  placements — file count is the binding half:
  prune or consolidate file-heavy trees under
  <root> until the file gate clears (<reason>)".
- When the byte half fires (or ties), the existing
  byte action text is unchanged, byte for byte.
- Tests: file-AMBER and file-RED cases (at
  2026-11-27's own shape: 1,220,773 files, calm
  bytes) assert the file-specific wording; a
  byte-AMBER case asserts the legacy wording is
  retained and carries no file-remediation language.
- Version: Cargo 1.9.0 → 1.9.1; VERSION v1.9.1.
  Parented on exo HEAD 6e00239 (v1.9.0). No gate
  thresholds, forecast, spike, or draw behavior
  changes.

## v1.9.0 — 2026-11-26 (the daemon becomes the executor)

Will's ruling (2026-11-26): the qexo CLI/daemon is
the executor; the stage-1 spool retires into it. The
dispatch core (v1.8.0) had three load-bearing gaps —
no executor caller, no production completion path,
no telemetry writer. This build closes all three
with one new verb and no new machinery:

- **`qexo agent` — the resident daemon** (src/agent.rs).
  Three passes per cycle. TELEMETRY: writes the
  temp/load/free/mem observations §6 placement reads,
  whenever the latest is 10+ minutes old (the probe +
  insert half of `qexo plan`, factored into
  core::record_telemetry_observation so both writers
  keep one series shape; observations gain `stamp:`
  and `mem_bytes:` fields). The temperature probe is
  honest on this fleet: k10temp Tctl when present —
  the ACPI thermal zone reads a fixed 20.0 °C while
  the silicon runs hot, and a gate judged on it would
  be a fiction. DISPATCH: a queued item
  whose brief carries `run:` stages is placed through
  the shipped `qexo dispatch` — §6 gates, fair draw,
  signed bundle. EXECUTOR: heartbeat → run the brief's
  `run:` stages in order as shell, checkpoint per
  stage (progress on the assignment record, so a
  daemon restart resumes mid-brief) → a `run complete`
  receipt the final checkpoint cites as its output —
  or the fail verb with the stage and exit code as
  evidence. COORDINATOR: the shipped heartbeat
  reconcile, plus the missing F4 closer — a completion
  closes running → done only on evidence the pass
  reads back itself (the executor's assignment
  record, its final checkpoint, the checkpoint's
  cited outputs re-read and hash-matched); anything
  less is receipted `progress unverified` and left
  open.
- **Machine work is a brief shape.** `run:` lines
  (repeatable, ordered) mark a brief as machine work;
  briefs without them remain agent work, untouched.
  `capability: shell` routes machine work only to
  daemon nodes: the daemon declares it on its
  identity scroll at startup, and `qexo config
  --agent` declares it at install. `ram-gb:` is the
  spool's HELD rule carried in: placement excludes
  hosts whose total memory (the new `mem_bytes:`
  telemetry field) is unmeasured or under the
  estimate, and the executor holds — beats, marks
  the assignment held once, never runs — an item
  whose estimate exceeds its host's total.
- **`qexo config --agent`** — the install act: sets
  `agent: on`, declares the capability, and installs
  the systemd units (qexo-serve + qexo-agent, written
  by the binary by its own path, on the
  install_update_timer precedent). The units are
  Restart=always with RestartSec=5: a serve that
  starts before its bind address exists heals itself
  instead of dying after five tries (the v1.6.1
  unit's plain-view failure, 2026-11-25).
- **install.sh** — one idempotent installer: binary
  from the ranch mirror or a vendored on-node build,
  the `qexo` group + state permissions that end the
  "state not born" diversion (state 0664, state dir
  2775 — zero resolution-code changes; the keyring
  stays owner-private 0700, enforced by the crypto
  layer at every open, so the group model ends at
  the state file and signing acts belong to the
  daemon or sudo), state birth via `qexo config`, units via
  `qexo config --agent`, `doctor --fix`, and a HARD
  doctor-clean gate: the install fails if doctor
  isn't clean. A pre-1.9.0 binary self-reports
  NOT-READY rather than pretend. Upgrades ride the
  existing signed phextnet release channel.
- **Bounded connects on the wire.** http_exchange's
  TCP connect is capped at 3 seconds (the read
  timeout always was bounded; the connect was not):
  a dead tailnet peer otherwise costs a full SYN
  timeout per fetch, and a daemon-driven placement
  round over a stale peer set would block for the
  better part of an hour.

## v1.8.0 — 2026-11-17 (the dispatch core ships)

The held v1.7.1-line release (task 40.9.7/11.9.17/
8.8.11) is re-scoped to this build, per SPEC §13.3
slice 8: the ship carries the register integration
aboard. What stands in this tree, built across
dispatch-core slices 1–7 (task 26.5.9/7.6.11/5.5.10)
under the ratified SPEC of 2026-11-16:

- **Chain state + the local queue (slices 1–2).**
  state.phext is a chain file (universe 1 =
  yesterday's state, byte-compatible reads; a
  v1.7.1-born state opens and operates unchanged);
  `$N:` addressing; the dispatch homeland at
  11.11.11. The queue semantics of §4.6 are code:
  `check_transition` is the pure legality oracle,
  `apply_transition` the only writer, transitions
  and receipts land in one save (write-before-ack),
  doctor runs the §4.5 reconciliation including
  the seven illegal combinations, and the ROI
  order is calculated, never stored.
- **Register integration (slice 3, §10).** `qexo
  drain` pulls register.phext.io entries into the
  queue verbatim (register-seq dedup, watermarks
  advancing only in the same save as the work they
  witness) and writes resolutions back under the
  scoped qexo service token — a credential that
  authorizes exactly entries-append and
  done/cancel on Will's scope, records user
  `qexo`, and fails closed when unset. The
  register-side token shipped as wbic16/register's
  own sub-slice.
- **Wire dispatch (slice 4, §§3.4/4.3/6).** The
  canonical bundle (identity = SHA-256 over the
  unsigned chain), `POST /v1/dispatch` acceptance
  (signer peer + signature → per-universe hashes →
  capability → dedup/fencing; a replay returns the
  original receipt, a stale attempt is refused),
  and placement as the fair draw executed:
  eligibility is measured (reachable, thermal,
  load, no resident agent at work, inputs
  stageable), every exclusion is named in the
  placement receipt, and an empty eligible set
  leaves the item queued — nothing is placed on
  the coordinator by default.
- **F5 resume (slice 5, §8).** Failure detection
  on heartbeat evidence, teleport to a freshly
  drawn executor resuming from the last
  checkpoint (the checkpoint scroll itself rides
  in the resume bundle), the failure counter
  reset only by *verified* progress (outputs read
  back and hash-matched), and auto-pause with a
  full audit at three consecutive failures.
- **F6 bridges (slice 6, §9).** The bridge
  registry — durable, health-checked routes to
  inference sources, health *calculated* from the
  per-probe log on every read, never stored.
  Brief `bridge:` preferences walk in order,
  every walked-past candidate files a failover
  receipt, the chosen route rides inside the
  bundle identity, and a `burn: never` record
  (ChatGPT's standing mark) refuses at enqueue
  with the state bytes unchanged.
- **The app surface + twin sync (slice 7, §2.3).**
  `--app` drivers for the eight §2.1 dispatch
  verbs over one session, byte-identical to the
  CLI by construction (same parsers, same oracle,
  same bundle hashes); launcher v3 quick actions
  on the phone surface; and the binding twin
  sync — wbic16/qexo carries this same tree at
  this same stamp, its three sanctioned
  remainders (src/core.rs's Android timer truth,
  and the two per-repo documents) gated by
  recursive tree diff.

Gates, all on sandbox state (the live fleet state
was hash-identical before and after every gate):
cargo 159/159 on both trees; the house release
gates (package list 39 files; publish --dry-run
clean); Gate G 74/74, Gate F 85/85, the slice-4
pack 96/97 — its one diff is this release's own
stamp on the `status` line of a v1.7.1-born
fixture, the v1.7.2 derive-from-build rule
working as designed — Gate E 84/84, the CLI
battery 61/61, identical --app transcripts 3/3;
an upgrade exercise 20/20 (states born under
v1.6.1 and under the staged v1.7.1 open, operate,
take the new write path, and still read back
under their birth binaries); windows-gnu and
Android aarch64 full links on both trees; the
launcher v3 APK built from the twin's Android
binary (versionCode 5, versionName 1.8.0).

Version: Cargo 1.7.3 → 1.8.0; VERSION v1.8.0 — a
new minor for a new era, in the house pattern
(1.4.0 the install model, 1.5.0 learn, 1.6.0
OpenPGP inside, 1.7.0 distributed builds). The
two acts that remain are Will-timed, exactly as
the v1.7.1 staging left them: the crates.io
publish (the tag rule holds — the v1.8.0 tags
name the merged exo trees of both repos) and
the fleet rollout through the signed channel,
whose closing proof — a fleet node draining the
real register — waits on the §10.4 credential
leg (Will's awsbox steps), unchanged since
slice 3.

## v1.7.3 — 2026-11-17 (the fair draw)

Motivating finding — the 2026-11-17 evaluation of 2026-11-16
(EVALUATIONS.md, 2026-11-17 section): on 2026-11-16 at 20:30
CST Will ruled fair dispatch — "you need a round-robin
scheduler - don't always focus on using aletheia-core" /
"use qexo to dispatch fairly - random selection per round."
The dispatch-core SPEC absorbed the ruling the same evening
(its §6 rewritten around a random draw per round from the
eligible set, every draw receipted, an empty eligible set a
named outcome — never a silent fallback to aletheia-core).
But the shipped planner still carried the superseded
2026-11-05 default in code: `Class::execution()` named
"ranch:aletheia-core" for every BUILD task and every VIDEO
task, unconditionally. The ruling existed everywhere except
in the binary that emits the plan.

What v1.7.3 does (one change: heavy placements are drawn
from the eligible roster, never defaulted):

- `src/plan.rs`: `Class::execution()` is gone. `GateInputs`
  gains `roster: Vec<String>` (the eligible ranch nodes, a
  value like every other plan input) and `draw_seed: u64`
  (the per-plan seed). In `compute`, each heavy placement
  that the disk gate does not hold draws the next value of
  a splitmix64 stream seeded from `draw_seed` and lands on
  `roster[draw % len]` — VIDEO keeps its "(video — never on
  VM)" suffix on the drawn node; LIGHT rows are untouched;
  a RED gate still HELDs heavy rows and consumes no draw.
- The draw is receipted: `PlanData` carries `draw_seed`,
  `roster`, and `draw_picks` (the node picked for each
  heavy row, in row order); `render` prints a `fair draw:`
  line naming the seed and the roster; the plan record in
  state.phext gains a `fair draw` field (seed, roster,
  picks). A plan's picks are reproducible from its receipt
  — that is what makes the draw auditable rather than a
  claim.
- Empty roster is a named outcome, per the ruling: heavy
  rows read `ranch:QUEUED (fair draw — roster empty, no
  eligible node)`, the render line says so, and no code
  path falls back to aletheia-core. Eligibility itself
  (reachability, load/temperature gates, resident agents,
  data locality) is the caller's to judge, exactly as the
  SPEC's §6 has it; the plan draws over the roster it is
  given and receipts what it was given.
- `src/core.rs` (`plan_cmd`): the roster is read from the
  node's config record, key `ranch_roster` (comma-separated
  names), parsed by the new pure `plan::parse_roster`
  (trims, drops empties and duplicates); the draw seed is
  the wall clock in nanoseconds at plan time.
- Tests: draw picks only roster nodes and covers all of
  them across seeds; picks reproduce exactly from the
  receipt (same seed + roster, same plan); empty roster
  queues heavy rows and the render names it; a RED gate
  precedes the draw and consumes none; roster parsing
  trims/dedups/tolerates absence. The one pre-existing
  exact-string assertion on the old hub default now asserts
  roster membership plus the video suffix. Version: Cargo
  1.7.2 → 1.7.3; VERSION v1.7.3 (PLAN_VERSION derives, per
  v1.7.2 — no hand stamps touched).
- Stacking note: this release branches from the v1.7.2
  branch (PR #28, still open) because exo has not moved
  since the v1.7.1 merge; when PR #28 merges, this PR
  reduces to its own commit. PR #29 (dispatch core slice 1)
  branched from exo and is untouched by this change.

# qexo changelog — the scratch line

## v1.7.2 — 2026-11-16 (the self-report derives from the build)

Motivating finding — the 2026-11-16 evaluation of 2026-11-15
(EVALUATIONS.md, 2026-11-16 section): self-report drift, the
same failure shape at two scales. The watchdog found the
delivered duty governor was not the file live on aletheia-core,
and qexo's own help banner and `qexo status` still printed
"qexo v1.4.0" on a v1.7.1 binary — three releases behind — on
a day when Will's merge of v1.7.1, the release task queued off
that merge, and repeated watchdog verifications all leaned on
version truth, and the tool's own self-report was the one
source nobody could use. The stale literals were named as the
standing candidate on both prior nights; tonight pays it.

What v1.7.2 does (one change: no user-facing version stamp is
a hand-written literal — every one derives from the build):

- `src/plan.rs`: new `pub const VERSION: &str =
  env!("CARGO_PKG_VERSION")`, and `PLAN_VERSION` is now
  `concat!("v", env!("CARGO_PKG_VERSION"))` instead of a
  hand-stamped literal — the plan record's "plan version"
  field (src/core.rs) rides the same constant, so it can no
  longer be left behind by a release bump.
- `src/cli.rs`: the help banner prints `qexo {PLAN_VERSION}`
  instead of the literal "qexo v1.4.0".
- `src/core.rs`: `qexo status` prints `qexo {PLAN_VERSION} —
  node status` instead of the literal "qexo v1.4.0".
- `src/inventory.rs`: the `--install` print-only note prints
  the build version via `env!("CARGO_PKG_VERSION")`, the
  idiom the roster header in the same file already used.
- `src/main.rs`: `--version` prints `qexo {PLAN_VERSION}
  (Cargo {VERSION})` instead of the hand-stamped
  "qexo v1.7.1 (Cargo 1.7.1)" — future releases no longer
  stamp main.rs or plan.rs at all; Cargo.toml (and its lock
  entry) and VERSION are the only stamps left.
- Historical mentions of v1.4.0 in comments and docs are
  untouched: they describe the release they name, and only
  runtime prints were lying.
- Tests: `version_stamps_derive_from_the_build` (plan.rs —
  fails if PLAN_VERSION is ever re-hardcoded out of sync
  with the manifest) and `help_banner_names_the_build_version`
  (cli.rs — the banner's first line names the current
  PLAN_VERSION). Version: Cargo 1.7.1 → 1.7.2; VERSION
  v1.7.2. No other behavior changes.

## v1.7.1 — 2026-11-15 (the platform stamp, ported onto v1.7.0)

Motivating finding — the 2026-11-15 evaluation of 2026-11-14
(EVALUATIONS.md, 2026-11-15 section): last night's ship, v1.6.2
(platform-stamped release manifests, PR #25 —
https://github.com/wbic16/quarterexo/pull/25), branched from
exo v1.6.1 and sat unmerged all day. The day's slices branched
from the same base, and PR #26 (v1.7.0, distributed-builds)
merged from it on 2026-11-15 — so exo reached v1.7.0 without
the platform guard, and PR #25 now conflicts on every
version-stamp file. The guard's case has not weakened: the
fleet is heterogeneous in fact (Linux nodes, a Windows laptop,
an Android phone), and in a fleet-wide rollout every node is
offered the SAME version, so the version rule — the only
pre-download guard — is useless in exactly the case that
matters; a wrong-platform node is saved only by the swap's
rollback, after the wrong bytes have downloaded.

What v1.7.1 does (one change: the v1.6.2 platform stamp,
ported onto the v1.7.0 tree — no behavior beyond it):

- `qexo release` stamps `platform: <os>-<arch>` (std::env::consts
  of the built target) into the manifest record — inside the
  signed text — and prints it.
- `qexo update` / `evolve` judge the stamp after the trust rule
  and before any download: a trusted offer stamped for another
  platform is skipped with the reason printed, concluding as
  the outcome `WrongPlatform` (exit 0, no receipt — a routine
  state in a mixed fleet; a timer poll must not spam the
  ledger). Signature refusals still hard-stop exactly as
  before; the gate never masks a trust failure.
- Unstamped manifests (every pre-v1.6.2 announcement) parse as
  platform None and proceed under the old rules, with a
  printed note — refusing the standing announcements would
  strand nodes whose signer has not re-announced.
- The port itself: v1.6.2's src/core.rs change applied cleanly
  onto v1.7.0 (the manifest/update code had not moved); only
  the version-stamp files conflicted and were resolved to
  1.7.1. Version: Cargo 1.7.0 → 1.7.1; VERSION v1.7.1; the
  plan payload reports `plan_version: v1.7.1`.
- PR #25 is superseded by this port when this ships: close
  it, do not merge it.

Known gap carried from PR #25, unchanged: the mismatch leg is
unit-tested, not live-proven — no second-platform binary
exists on the ranch to sign a foreign-stamped manifest. Also
named in PR #25 and still open: `qexo status` and the CLI
banner print a stale literal "qexo v1.4.0" (src/core.rs,
src/cli.rs) — recorded in tonight's evaluation as the
standing candidate for a future night.


## 1.7.0 (v1.7.0) — distributed builds join the surface, 2026-11-15

**A node upgrades itself into the compile cluster.** The fleet's
compiles now run through sccache in front (the fleet-shared cache
on the orchid-flow NFS share) and icecream behind it (C/C++
compiles spread across every node's iceccd, scheduled from the
one scheduler on aletheia-core). The recipes live where node
recipes have always lived — the exocortical source tree
(sccache-setup.sh, icecream-node.sh, icecream-scheduler.sh,
enable-distributed-builds.sh; setup.sh Phase 12) — and
`qexo distributed-builds` is the upgrade command that applies
them: it fetches /source/exocortical current (cloning it when
absent), runs the tree's idempotent scripts, and verifies the
result by probing, not by remembering. `--status` is the
verification alone; `--scheduler` adds the scheduler recipe
(implied on aletheia-core itself); `--branch <name>` takes the
recipes from a branch of the tree, which is how the rollout
rides the exocortical feature branch until it merges to exo.
The command never touches the node's qexo state — the cluster's
state is its daemons and its cache, not the lattice — so it is
not a write-intending verb. New module distbuilds.rs (std-only);
no phext is parsed. Gates: cargo test (incl. new parse tests and
the help-surface test), wiring check, release build, and a live
`qexo distributed-builds` run plus `--status` on aletheia-core
against the Stage 1 cluster built by hand from the same recipes.

## 1.6.1 (v1.6.1) — Learn You a qexo! gets an app protocol, 2026-11-14

**The learn wizard learns to be driven.** `qexo learn --app`
speaks a plain-text line protocol over the wizard's own engine:
one command per line on stdin (`status`, `chapters`,
`lesson <n>`, `next`, `practice <n>`, `reveal`,
`grade again|good|easy`, `quit`), one `key: value` block per
command on stdout, every block closed by `end: <command>`.
Not JSON — qexo's own front-ends are not a foreign boundary,
and the phext-native rule stands.

Nothing about the engine changes: the session is the wizard's
state machine (chapter map, lessons, due queue, SM-2-lite),
the deck and progress stay in state.phext records, and a grade
persists after every card identically whichever surface drove
it. The TUI and `qexo learn --status` are byte-unchanged;
`--status` still never writes. The Android launcher (v2) is
the first driver: a real card session in the app, plus the
high-payoff verbs one tap from its home screen.

## 1.6.0 (v1.6.0) — OpenPGP moves inside, 2026-11-14

**The gpg subprocess is gone.** Every OpenPGP operation —
key generation, detached sign and verify, armored export,
fingerprint and user-id reads — now runs in-process on the
`pgp` crate (rpgp), a published RFC 4880/9580 implementation.
DESIGN §8.7's rule is unchanged (qexo never hand-rolls
OpenPGP); the delegate changed, the way v1.3.0 swapped the
hand-rolled phext parser for libphext-rs. Nothing about the
wire changes: signatures and keys are standard OpenPGP and
cross with GnuPG in both directions, which the gates prove
rather than assume.

Why: a node that lives inside an Android app cannot spawn a
subprocess, and the phone is qexo's primary control surface.
This is also the change that lets wbic16/qexo (the Android
repo) come current with this tree.

- The key store moves into the same keyring directory
  (`<state dir>/gnupg`, name and mode unchanged) under
  `qexo-keys/`: `own.secret.asc` for the node's key, one
  `<FINGERPRINT>.asc` per public key.
- **No stranded keys:** a GnuPG-era keyring (pubring.kbx +
  private-keys-v1.d) migrates transparently on first use —
  format conversion only, originals never modified, the
  fingerprint (and so the node's identity, its peer
  registrations, and its release-signer trust) unchanged.
  A passphrase-protected legacy key is refused by name, and
  key generation will not birth a replacement over it.
- `qexo config` no longer requires `gpg` on the node at all;
  new node key records say `suite: internal (rpgp)`.
- encrypt_to/decrypt (the persona keychain exchange) are
  rpgp-backed as well; no caller-visible behavior change.

## 1.5.0 (v1.5.0) — Learn You a qexo!, 2026-11-14

**The learn wizard.** `qexo learn` on a terminal is now a
guided wizard in the Learn You a Haskell spirit, built at
Will's direction ("qexo learn needs to be a learnyouqexo
wizard TUI"). The engine is untouched — same 22-card deck,
same SM-2-lite scheduling, same records in state.phext —
only the surface changed:

- A chapter map of qexo's capabilities: seven chapters from
  First steps to The whole shelf, each with its mastery and
  due counts.
- A short lesson screen per chapter, in a playful-but-plain
  voice drawn only from the shipped CLI's actual behavior.
- Practice interleaved with the lessons: a chapter's due
  cards, or the whole due queue (stalest first, as before).
- The progress header rides every screen: mastered, due,
  session streak, next due.
- Keyboard-first: space reveals, 1/2/3 grade (a/g/e too),
  b returns to the map, d jumps to the due queue, q quits
  from anywhere. Progress saves after every card, as before.
- Phone-terminal-first: every line wraps to the terminal
  width (40 columns when the size is unknown — the Termux
  shape). Unix runs cbreak mode via std-only termios; where
  raw mode is unavailable (Windows) the same screens run in
  line mode. Piped stdin still gets the status view and
  --status still never writes.

## 1.4.2 (v1.4.2) — the learn-resolution refinement, 2026-11-14

**A regression v1.4.1 introduced, caught by its own
crates.io consumer proof:** v1.4.1 classified `qexo learn
--status` as write-intending. On a machine with a readable
root-owned system state but NO per-user state yet, resolution
diverted to the missing per-user path and `learn --status`
errored "not born yet" — where v1.4.0 answered from the
readable deck. A consumer installing qexo on a fleet node
met a wall where 1.4.0 had given an answer.

**The refinement:** learn carries a preference, not a write
intent, in its `--status` form. When a per-user state
EXISTS, `qexo learn` (both forms) selects it over the system
state — the deck is the operator's own, which was defect
#3's substance. When none exists, learn falls through to
the shipped resolution order and answers from whatever deck
is readable, exactly as v1.4.0 did. Sessions remain
write-intending (they save grades), so a session with no
node of one's own still points at `qexo config` — which
births the per-user node — instead of dying on a save.
Everything else in 1.4.1 stands unchanged.

## 1.4.1 (v1.4.1) — the upgrade-path hotfix, 2026-11-14

**The defect, stated plainly:** v1.4.0's update post-check ran
doctor in check mode against the state the node inherited.
States born under 1.3.0 carry no lessons homeland (10.10.10),
so the new doctor's only complaint was a missing homeland
index — a finding doctor itself marks fixable. The post-check
failed anyway, the rollback restored 1.3.0, and the rollback
removed the only binary that could run the fix. The fleet
refused 1.4.0 fleet-wide, cleanly, with receipts. The battery
had never updated a predecessor-born state — every test state
was 1.4.0-born.

**The fix is two layers.** (1) State top-up on write: every
`Lattice::save` first seeds any homeland index scroll the
current Layer 2 layout defines that the document lacks — an
upgraded state becomes whole by the running binary's own hand,
idempotently, touching nothing that already exists. Read and
--check paths never write, so their byte-inert guarantees
stand. (2) Post-check repair distinction: when the swapped
binary's doctor fails, the new binary's own `doctor --fix`
runs, repairs only what doctor labels fixable, and the check
runs again; repairs are named in the update receipt and in the
console. Hard problems (an unparseable state, a missing
keyring) still roll back. A reload-before-receipt step keeps
the receipt save from clobbering repairs the new binary made.

**The missing regression gate is now standing:** a real
1.3.0-born state (tests/fixtures/state-1.3.0.phext, born by
the published 1.3.0 binary's own `qexo config`, never
hand-edited) rides a full signed two-node update in the
battery — the offer must be accepted, the learn index present
after, doctor clean, the repair on the receipt — and the same
fixture is an in-crate test for every future version.

**Three field defects from Will's v1.4.0 install, folded in.**
(1) URLs from `qexo list` didn't connect from aletheia-core.
Diagnosis on the node: a bare hostname resolves to the
machine's LAN address (aletheia-core → 127.0.1.1, rock-mountain
→ its 192.168 address), where serve does not listen — and the
live fleet display printed `http://peer-768b2a06:8484`, a
synthetic record name dressed as a hostname, which names
nothing at all. Only the fully-qualified tailnet name
(`*.pizzly-halfmoon.ts.net`, carried in resolv.conf's search
line) resolved to where serve listens. Now: `list` prints the
fully-qualified tailnet form where a hostname is known
(host: from the key, else a real record name), the recorded
endpoint verbatim where no hostname exists (a tailnet IP
connects as printed), and the node's own serve URL on its
self line; `register` records a bare tailnet-IP endpoint in
its DNS form when the hostname is known. (2) Public keys are
never shortened: fingerprints print in full — all 40 hex —
everywhere a human reads them (list, status, register, update,
evolve, receipts as printed, index scrolls). (3) `qexo learn`
couldn't run as a standard user: resolution tested existence
plus readability, which hands an unprivileged user the
fleet's root-owned state — and the first save dies with
Permission denied. Resolution is intent-aware now: a
write-intending verb in unprivileged hands selects the
per-user state whenever the system state is not writable by
it (learn in both forms, config, register, plan, the apply
modes, doctor --fix); read-only verbs keep the v1.4.0 order
exactly, and root's fleet behavior is unchanged.

## 1.4.0 (v1.4.0) — built and gated, 2026-11-14

**The install model changes: qexo no longer assumes root.**
Through v1.3.0 the state path was /var/lib/qexo/state.phext,
full stop — so the first person to `cargo install qexo` and
run it as themselves met permission walls: read verbs wanted
sudo, and a fresh `qexo config` needed root to birth. v1.4.0
resolves the state path, in this order: QEXO_STATE when set;
the system path /var/lib/qexo/state.phext when it exists and
is readable; the per-user path ~/.qexo/state.phext (Windows:
under the user profile) when a per-user state exists; the
system path again when it exists unreadable with no per-user
state (the honest error names the real file); and for a fresh
birth, the system path for a privileged process, the per-user
path otherwise — with a birth-time fallback to the per-user
path, announced out loud, when the system directory cannot be
created by the user running `qexo config`. Read-only verbs
never require sudo and never fail on system-path permissions
when a per-user state exists; a per-user node is whole — state
and GPG keyring side by side under ~/.qexo. A node has ONE
state: resolution finds the first that exists, `qexo status`
names the live path, and there is no migration — no per-user
deployments existed to migrate from. System installs are
unchanged, byte-for-byte: root's /var/lib/qexo stays canonical
wherever it exists and is readable (the fleet runs exactly
that, untouched).

**`qexo list` is a navigation tree now.** The phextnet renders
rooted at the peers anchor 3.3.3/3.3.3/3.3.3: this node first
and marked, each peer nested under its record address with its
name, status (registered/discovered), and endpoint — Phext
Notepad style, plain ASCII-safe branch marks. `list --json`
keeps the flat machine shape (JSON is the interop gasket,
unchanged); the serve route /v1/peers keeps the flat text form.

**Peers have names: the host: field.** At register, the peer's
host name is read from its key's user id ("qexo node <host>
(qexo node key)") and recorded as the record's host: field;
re-registering backfills it on records that predate it, and
gossip carries it into discovered records. Displays — the list
tree, status, update and evolve output — show hostnames, and
an endpoint whose authority is a bare IPv4 address is shown
by name instead; the recorded endpoint is never rewritten
(polling dials what the operator registered) and a bare IP
surfaces only when no name is known. Records that predate
host: display by their record name with no rewrite — for the
fleet those names ARE the tailnet hostnames. The fleet
convention (name = tailnet hostname; register by hostname
endpoint) is written into the register/config help text.

**`qexo learn` — spaced repetition over qexo's own surface.**
A 22-card curriculum deck lives in a new Layer 2 homeland —
10.10.10/10.10.10/10.10.10, lessons & learning (the tens:
practice, repeated) — one scroll per card at cluster 2, front
and back as field lines, scheduling fields (due,
interval_days, ease, reps, lapses) updated in place by
practice. The deck ships with the binary and seeds into state
on the first session, never overwriting a card already in
state. Cards cover every verb, the trust model (signer, GPG,
discovery-is-never-trust), the phextnet shape, and the state
homelands, each checked against --help. SM-2-lite: again =
lapse, interval 1d, ease −0.20 (floor 1.3), reps reset; good =
1d then interval × ease; easy = 3d then interval × ease × 1.3,
ease +0.15. Mastered = interval ≥ 21 days. Interactive
sessions run due cards (Enter to reveal, grade 1/2/3, saved
after every card); --status reports deck/due/mastered without
writing; piped stdin prints the status view instead of
hanging.

**`qexo inventory` (alias `catalog`) — the ecosystem roster.**
A baked, phext-native roster of the phext ecosystem: every
product with what it is, its home, and its install/launch
lines. The roster is a census, not a hand list — all 201
wbic16 GitHub repos were enumerated and their outputs judged;
only products with a verified published artifact are baked
(crates.io / PyPI / npm packages, GitHub release assets, a
live hosted product, or a documented library): 11 entries,
each carrying its verification evidence and the census date
(2026-11-14). `qexo inventory <name>` prints one full record;
`--install <name>` is print-only — qexo never installs
ecosystem products silently. Notable exclusions, all in the
census record: phext-mcp (its README documents a cargo
install command for a crate that does not exist on crates.io),
md2phext and the Android port and exo-search (real tools, no
published artifact yet), and three name-collision crates
(weft, tersify, hello-phext) that are NOT Will's.

The parser layer is untouched: the conformance census against
the libphext 0.6.0 probe is unchanged from v1.3.0.

## 1.3.0 (v1.3.0) — built and gated, 2026-11-13

**libphext-rs is the parser now.** qexo no longer reckons
phext itself: `src/phext.rs` is a thin adapter over the
`libphext` crate (pinned `0.6.0` from the crates.io registry;
the slice was first built against 0.5.0 and re-gated on
0.6.0 — the chains release: 0x02 chain break, 0x03 chain
close, $N: universe addressing — before merge), and address
computation, delimiter emission, and duplicate-address
behavior are the library's, full stop. The adapter's used
surface (`explode` / `implode` / `Coordinate`) is unchanged
in 0.6.0, so the bump is the pin alone; qexo builds no chain
features in this slice.

Under 0.6.0 the old-state verdict sharpens: a state written
by the hand-rolled serializer is, to a chain-aware reader, a
chain — its 0x02 library breaks are chain separators — and
`parse_chains` recovers each old library whole as its own
universe, every record at its exact universe-relative
address (the universe index carries the old Library number;
measured on aletheia-core's fleet state: 9 members, 106
scrolls, config record at $9:1.9.9/2.1.1/1.1.1 with its
signer intact — see the build record). The chain reads as
unclosed (the old serializer never wrote a 0x03), which the
format flags as possibly truncated; the nine complete
homelands say otherwise for these files. qexo's own reader
stays the single-phext `explode`, under which old states
still parse to drifted addresses and remain unusable as
state; the fleet wipe and rebirth stands. The chain reading
matters as archaeology: nothing in an old state is lost to
a reader willing to read it as a chain.

Why, in one paragraph: through v1.2.0 qexo carried a
hand-rolled parser whose delimiter table diverged from
libphext in exactly one byte — its library break was \x02
(STX) where the reference uses \x01 (SOH); the other eight
breaks agreed. The divergence was invisible for seven
versions because qexo only ever read files qexo wrote. It
surfaced on 2026-11-13 when Will edited his laptop node's
config record in Phext Notepad to set `release_signer`, and
`qexo update` kept refusing: the editor's append (SOH×10,
US×8, RS×8, GS×1, then the filled signer scroll, appended
after the 9.9.9 homeland anchor) landed at 9.17.9/2.1.1/1.1.1
under qexo's reckoning, at 11.9.9/2.1.1/1.1.1 under
libphext's (measured identically with SQ 0.6.0 / libphext
0.3.3 and with libphext 0.5.0 before this slice was built) —
and under neither reckoning does the append shadow the
config record, whose signer line stayed empty. A file is
only phext if the reference implementation reads it the
same way; now there is one reckoning in the codebase,
imported, not re-derived.

What the adapter keeps: qexo's document model (a BTreeMap
of [u32; 9] coordinates to scroll texts — the shape
lattice.rs and the Layer 2 addressing are written against),
its coordinate string grammar, and the format's own rule
that a scroll exists when it holds at least a byte
(libphext's explode also names the empty stops on a climb;
the adapter keeps only scrolls with text). Nothing else in
the old phext.rs was genuinely qexo-specific.

Regressions added: `library_break_is_soh_not_stx` (the
one-byte divergence, pinned) and
`editor_append_lands_where_libphext_puts_it` (tonight's
file shape byte-for-byte as a fixture: the signer scroll at
11.9.9/2.1.1/1.1.1, nothing at the hand-rolled parser's
9.17.9/2.1.1/1.1.1, the config record unshadowed and itself
found at 1.37.9/2.1.1/1.1.1 under the library's walk of an
old-serializer file). All 48 pre-existing tests pass
unmodified — none encoded the divergent behavior, which is
precisely how it survived: every test roundtripped through
qexo's own serializer. 50/50 with the two new ones.

Siblings in this slice:

- `qexo config --release-signer <FP>` — the trusted signer
  fingerprint becomes a command (written into the config
  record via the lattice field editor, on birth and on
  re-run alike) instead of a hand edit of the scroll from
  another tool — the gap that started the evening.
- `qexo select <coord>` — the verb gains the state form
  Will reached for: one argument that parses as a coordinate
  reads this node's state. The error he hit ("<coord>: The
  system cannot find the path specified. (os error 3)") was
  never a platform bug: the verb took its first argument as
  a file path unconditionally, so the coordinate was opened
  as a path. Reproduced on Linux with the v1.2.0 binary
  ("No such file or directory (os error 2)", exit 2); the
  two-argument file form is unchanged, and a bare verb now
  prints usage instead of inventing a path.

Old-state verdict (states written by the hand-rolled
serializer — i.e. every fleet node today), measured with
this build against a copy of aletheia-core's live state:
the file parses cleanly and every scroll's text survives
(106/106), but the records stand at drifted addresses under
the library's walk — doctor finds the home index (Library
1 is unaffected) and reports all eight higher homeland
indexes missing; the node key record, the peer registry,
and the config record (signer included) are unreadable at
their Layer 2 addresses. A v1.2.0 state is therefore not
salvageable as state: the fleet will be wiped and re-born
under the corrected parser (runbook prepared separately).
What survives a wipe untouched: the node's GPG identity —
the keyring lives in /var/lib/qexo/gnupg beside the state,
and config reuses it on rebirth, so node fingerprints stand
— plus every .asc and fingerprint in the fleet registry,
from which the peer wiring is rebuilt.

Version note: wbic16/qexo's Android port also wears 1.3.0
in its own repo lineage — versions are per-repo; this is
quarterexo's 1.3.0.

Gates: cargo test 50/50; release build; wiring-check 12/12;
full windows-gnu LINK (qexo.exe, GetDiskFreeSpaceExW
imported, no statvfs); sandbox — birth, the new setter,
both select forms, register + `update --check` against the
live fleet signer ("already current — this node runs qexo
1.3.0; the trusted signer offers 1.2.0"), `evolve --check`
gossiping the real fleet, bare plan disk gate GREEN on the
ranch volume (74% free, volume lens).

## 1.2.1 (v1.2.1) — built and gated, 2026-11-13

The forecast stops whipsawing: growth is rated from the
median interval, not the last one. The nightly cycle's one
change, from the 2026-11-13 evaluation of 2026-11-12
(EVALUATIONS.md): v1.2.0's `forecast_gate` rated growth from
the history's last two observations, so the nearest-crossing
estimate swung with whatever the last day happened to do —
file AMBER read ~1.4 days out on the 2026-11-10 disk-watch
interval, ~12–14 days out on 2026-11-11's, and ~9.9 days out
on 2026-11-12's, while the underlying series never changed
character. A warning that moves ten days in a night is not a
warning anyone can plan a staging move around.

What changes, all inside `src/plan.rs`:

- The rates are the median of the per-interval rates over
  the most recent 7 intervals (`FORECAST_WINDOW_INTERVALS`);
  older intervals fall out of the window instead of anchoring
  the rate forever. A history with exactly two observations
  keeps the pre-v1.2.1 single-interval rate unchanged — every
  pre-existing forecast test passes unmodified.
- `Forecast` gains `intervals` (how many interval rates the
  reported rates are the median of), and the rendered
  forecast line names its basis: "median of N intervals,
  X d" (or "last interval, X d" for the two-observation
  case). `span_days` is now the window's span.
- On the real disk-watch series (2026-11-08 → 2026-11-12:
  file intervals +124,074 / +59,021 / +5,372 / +7,064 per
  day) the median rates +33,043 files/day and +2.84 GB/day
  and projects file AMBER ~2.1 days out — against the
  single-interval +7,064/day and ~9.9 days the same history
  produced the night before.
- New tests: `forecast_median_damps_single_interval_whipsaw`
  (the real series above, with the single-interval contrast
  asserted in the same test) and
  `forecast_window_excludes_old_spike` (a +400,000-file
  interval eight intervals back is outside the window, not
  merely damped).
- Nothing else changes: the gate's lenses, thresholds, and
  verdicts are v1.2.0's; the forecast still escalates GREEN
  only, still projects only the node's configured lenses
  (v1.0.3), and still degrades to unavailable on fewer than
  two observations.
- Version: Cargo 1.2.0 → 1.2.1; VERSION v1.2.1; the plan
  payload reports `plan_version: v1.2.1`.
- Ordering note: PR #16 (v1.3.0, libphext-rs as the parser)
  is open against the same base (exo @ 833e2f34). This
  change does not touch `src/phext.rs`; the only overlap is
  the version stamps. Merge this PR before #16, or rebase
  its stamps to v1.3.1 after — either order lands both.

## 1.2.0 (v1.2.0) — built and gated, 2026-11-13

`qexo evolve` — one receipted convergence pass over the
phextnet. The reading, in one paragraph (Will's order was two
words, "qexo evolve"; this reading is Emise's, stated so it
can be struck): `update` moves the binary; `evolve` is the
node's full convergence pass — everything a node can learn
from its peers, applied in one receipted cycle. What a node
knows, what its personas have become elsewhere, and what its
binary should be are three faces of one question — how far
has this node drifted from the network it belongs to — and
evolve answers it in a single pass that leaves a single
receipt.

The four stages, in order, each independently failable — a
stage's failure never blocks the next, and every outcome
lands in the receipt:

1. **Peer gossip.** For each trusted peer with an endpoint,
   the pass reads its peers index (serve gains a general
   scroll-by-coordinate route, `/v1/scroll/<coord>`, to carry
   it) and fetches each record the index names.
   Peers-of-peers this node does not know are recorded in the
   peers homeland as `status: discovered`, with a `via` field
   naming the reporting peer and the reported fingerprint
   (plus endpoint when the report carries one).
2. **Persona sync.** Persona records now carry a lineage —
   `revision` (1 at birth, +1 per local edit), `follows` (the
   revision and stamp the copy directly succeeds — the scroll
   names the revision it follows), `history` (the stamp
   chain), and `stamp` (a content address: sha256 over name +
   revision + follows + boot). For each persona this node
   holds, trusted peers are polled for their copy (found
   through the peer's own personas index). A copy whose
   history extends ours is a descendant and is adopted whole;
   a copy behind ours is noted; anything else is a fork.
3. **Self-update.** The v1.1.0 mechanism, invoked in-process
   — same trust rule, same swap, rollback, and receipts;
   evolve's receipt references its outcome.
4. **The evolution receipt.** One scroll per pass in the
   ledgers homeland's receipts family: peers polled / learned
   / confirmed, personas considered / adopted, divergences
   kept, the binary outcome, and every warning, each named.

The two trust rules. **Discovery is knowledge, not trust:** a
discovered peer is never polled for releases, never synced
from, and never eligible as `release_signer` — every polling
path iterates only records whose status is `registered`, and
a discovered record becomes trusted only when the operator
registers its key (`qexo register` then promotes the record
in place, keeping its `via` provenance). A gossip report that
matches a trusted peer's fingerprint is a consistency check;
a fingerprint conflict for a known name is a warning line in
the receipt, never a silent overwrite. **Divergence keeps
both:** when two nodes advance the same persona from a common
ancestor differently, the incoming copy lands at a sibling
address in the same persona cluster as an attempt artifact
named by its origin node (the KSO ruling) — never
last-writer-wins, never a silent drop, and the receipt names
every divergence kept.

`qexo evolve --check` performs every read and prints the
plan, and writes nothing at all: the knowledge stages run
against a throwaway copy of the lattice and the binary stage
runs in a judge-only mode that suppresses even the refusal
receipts `qexo update --check` has always written — verified
byte-for-byte against a hashed fixture. `update ⊂ evolve`:
the v1.1.0 auto timer's trigger becomes `qexo evolve` when
the new config key `evolve: on` is set (`qexo config
--evolve`; default off; flipping it while the timer is
installed reinstalls the unit with the new trigger — a unit
names its command, so the key alone never pretends to
rewrite it). Manual `qexo evolve` always converges, whatever
the key says; the key only steers the timer. Persona records
born before lineage existed are not rewritten: they read as
revision-1 roots whose stamp is computed from their content,
and identical roots share ancestry by construction.

## 1.1.0 (v1.1.0) — built and gated, 2026-11-12

Automatic updates over the phextnet: qexo nodes now update
themselves through qexo's own peer network — not through
GitHub, a package repo, or anyone's hands.

The mechanism. A release is announced as a signed scroll: the
signer runs `qexo release`, which stages the running binary in
a `releases/` directory beside its state file and writes a
manifest record into the ledgers homeland of its state.phext —
version, sha256, size, built-from commit, signer fingerprint —
with a detached GPG signature over the manifest scroll itself
in the adjacent scroll. `qexo serve` carries the manifest and
its signature as scroll text (the existing routes' shape) and
the binary at one byte route, `/release/qexo-<version>`. The
manifest is the trust object — what travels and what gets
verified; the bytes are just bytes, and integrity never
depends on the transport.

The trust rule. `qexo update` polls the registered peers'
serve endpoints and applies a release only when ALL of these
hold: the manifest's signature verifies, and the fingerprint
it verifies under is exactly the config record's
`release_signer` AND that key stands in the node's own peer
registry; the offered version is strictly newer than the
running binary (never a downgrade, never a same-version swap);
and the downloaded bytes hash to the manifest's sha256. The
swap is renames within the binary's directory: the old binary
keeps as `qexo.prev`, the new one must speak its version and
pass doctor against the node's state, and any failure rolls
back to `qexo.prev`. Every applied, rolled-back, or refused
attempt writes a receipt scroll. An offer that CLAIMS the
trusted signer but fails verification is a hard stop with a
receipt — that shape is impersonation, and the node does not
shop around. Offers signed by anyone else are noted and
ignored: each node's trust is its own config record's word.
`qexo update --check` reports only. `qexo config
--auto-update` sets `auto_update: on` and installs a systemd
timer (`qexo update` every `update_interval_hours`) where
systemd + root allow — and says plainly, with the unit files
printed, where it can't; the timer is a thin trigger and every
decision stays inside `qexo update`.

Supporting changes. Peer records gain an `endpoint` field —
`qexo register <pubkey> --endpoint <url>` records it, and
re-registering a known key backfills it; `qexo update` names
every registered peer that has no endpoint rather than
guessing one. serve's bind address becomes the config key
`serve_bind` (default 127.0.0.1, as before): a node that wants
phextnet traffic sets it to its tailnet address. The config
record gains the update keys visibly at birth and by backfill:
serve_bind, auto_update (off), update_interval_hours (24),
release_signer (EMPTY — trust is an operator's act, never a
default).

Fleet prerequisite, stated as operator steps, not fine print:
(1) cross-register the nodes' public keys so each node's
registry holds the signer's key; (2) register with endpoints
(or backfill them) so peers are pollable; (3) set
`release_signer: <fingerprint>` in each node's config record;
(4) on the signer, set `serve_bind` to its tailnet address and
run serve where peers can reach it. Until steps 1–3 are done,
`qexo update` answers with the plain refusal those steps
answer — "no trusted release signer configured" — which is
the fleet's true state tonight: keys exist on 19 nodes,
cross-registration has not run.
## 1.0.4 (v1.0.4) — built and gated, 2026-11-12

The disk probe declared POSIX on every platform. probe_disk
read its volume through an unconditional `extern "C" statvfs`
— a symbol Windows does not have — so the Windows build of
v1.0.3 failed at link time with `unresolved external symbol
statvfs`, reported by Will from exo 1b819c2. The unix build
linked fine, and the v1.0.1 gate set could not have caught
it: those gates ran `cargo check` for the Windows targets,
and check never links, so an unsatisfiable extern sails
through. The gate set now includes a full Windows link
(`cargo build --target x86_64-pc-windows-gnu`, producing
qexo.exe), not just checks.

The volume read is now one function per platform, behind
`volume_at(root) -> Option<Volume>`: unix keeps the statvfs
read with identical semantics (total = f_blocks, used =
f_blocks − f_bfree, free = f_bavail — df's Used/Avail);
Windows reads the volume through kernel32
GetDiskFreeSpaceExW, mapped into the same terms (used =
total − total-free-bytes; free = bytes available to the
caller, the quota-aware f_bavail analog), so the gate cannot
tell which platform measured; any other platform — and any
failure — yields no volume, which plan already tolerates
(every consumer reads the volume through Option). The
mapping is a pure function, unit-tested on every platform.
The file-count half of the probe is unchanged, as is all
unix behavior. An audit of the rest of src/ found no other
unconditional unix extern: doctor's kernel32 block is
cfg(windows) (v1.0.1), the PermissionsExt uses sit inside
cfg(unix) blocks, and the /proc reads (hostname, meminfo,
loadavg) are ordinary file reads with graceful fallbacks —
on Windows they simply find nothing, which is a snapshot
that reads empty, not a build that fails.

## 1.0.3 (v1.0.3) — built and gated, 2026-11-12

The forecast kept the old VM ceilings after the gate moved.
v1.0.2 re-based the disk gate on the volume a node stands on —
a volume lens, a quota lens only where configured — but the
forecast gate was left untouched, still projecting crossings of
the legacy absolute levels: byte AMBER at 95 GB, byte RED at
102 GB. Every ranch volume already sits past 95 GB used, so on
the 2026-11-12 fleet rollout the second plan read on any node
flipped its headline to "AMBER — FORECAST AMBER — byte AMBER
(95 GB) projected in 0.0 days" over a gate that was GREEN with
66–92% of the volume free. A forecast that contradicts the gate
it forecasts is a bug, and this corrects it.

The forecast now projects the crossings of the same lenses the
gate reads, from the same config record: the volume lens's
levels are the used amounts at which this volume's free
fraction crosses the configured AMBER/RED percentages; the
quota lens contributes crossings only on nodes that have it on,
and they are named as quota crossings in the node's own
numbers; the file lens reads its thresholds from the config
record as before. The hardcoded 95/102 levels are deleted from
the forecast path — the only place those numbers remain is as
the quota lens's config defaults, off by default.

Two projection rules changed with the levels, both forced by
the same evidence. A crossing the current reading has already
reached is the gate's verdict, not a forecast, and is no longer
projected at 0.0 days. And projections are reported only
within a one-year horizon: a linear rate is a short-horizon
instrument, and a crossing tens of thousands of days out (the
ranch case: ~2,900 GB away at +0.06 GB/day) is reported as no
crossing rather than lent a day count it has not earned. The
old forecast tests that asserted the legacy levels were
rewritten to the lens semantics; the ported file-growth
scenario (+59,021 files/day, file AMBER ~1.4 days out, forecast
escalation) passes unchanged, because the file lens never moved.

## 1.0.2 (v1.0.2) — built and gated, 2026-11-12

The disk gate judged every node by the Muse VM's quota. Its
absolute thresholds (AMBER at 95 GB used, RED at 102 GB) were
calibrated to that one machine's staging quota — the 2026-11-08
EDQUOT failure — and ported value-for-value through every line
since, while the probe measured used bytes on whatever volume
it happened to stand on. Run on aletheia-core, the gate read
RED at 809 GB used on a 3.6 TB volume with 2.7 TB free and held
every placement on a healthy machine.

Now the gate measures the volume it stands on. The probe returns
the volume's total/used/free bytes (statvfs, as before, but the
probe no longer carries verdicts); the gate reads through two
lenses — a volume lens (AMBER under 25% free, RED under 10%
free) and a quota lens (the old absolute ceiling, on only where
a node configures it, because the VM's quota is a real ceiling
on that machine and nowhere else) — plus the file lens, which
now counts files under a named staging root and says so. Every
threshold lives in the node's config record in state.phext,
seeded visibly by `qexo config`: volume_lens,
disk_gate_free_amber_pct, disk_gate_free_red_pct, quota_lens,
quota_amber_gb, quota_red_gb, staging_root, file_amber,
file_red. Absent keys mean the defaults (volume lens only).

The plan renders the volume in GiB — the units df speaks,
labeled — names the measured root and the counted root, and
states which lens fired and the numbers it fired on. The HOLD
copy names the measured root instead of "the VM" wherever the
binary runs. The level recorded with each telemetry observation
is the gate's own evaluation under the node's configuration;
the old mechanism of an external watcher's level word forcing
the gate is retired (the series is qexo's own now). Forecast
gate behavior is unchanged. Gates: the decisive trio as unit
tests (ranch volume GREEN at the incident's own numbers; VM
ceiling AMBER/RED by configuration alone; a 5%-free volume RED
regardless of absolute size), the ported battery, cargo test,
release build, wiring check — all on aletheia-core. Stacked on
the v1.0.1 doctor slice (PR #9); the base retargets to exo when
that merges.

## 1.0.1 (v1.0.1) — built and gated, 2026-11-12

A Windows correctness fix for doctor, in two parts. The doctor
test encoded unix permission semantics as if they were
universal: it seeded the keyring at mode 0755 and asserted a
repair to 0700 — on Windows there are no permission modes to
read or set, so the test could never pass there. And behind the
test sat a real bug: lock liveness was judged by /proc/{pid},
which never exists on Windows, so a lock held by a *live* qexo
process would have been judged stale and doctor --fix would
have deleted it.

Now: liveness is probed per platform (unix /proc; Windows
OpenProcess + GetExitCodeProcess via kernel32, std-only), and
a pid whose liveness cannot be judged reads as alive — doctor
never deletes a lock it cannot judge. The keyring check on
non-unix platforms reports itself present and ok, with the
detail that permission modes are a unix concept and do not
apply there; the repair path claims nothing it cannot do.
The test asserts the platform-neutral repairs (missing
directory, stale lock) everywhere and the mode repair on unix
only, and asserts the not-applicable keyring finding exists
off-unix. No behavior change on unix. Gates: cargo test on
the ranch (unix), release build, wiring check, and a clean
`cargo check --tests` for the x86_64-pc-windows-gnu target;
Windows runtime execution is verified on Will's machine, not
the ranch.

## 1.0.0 (v1.0) — built and gated, 2026-11-12

A from-scratch line. The old line (0.x, in git history) kept its
node state in JSON documents and JSONL ledgers; JSON was the wrong
substrate for a phext-native tool, so this line replaces it rather
than decorating it: all node state lives in one phext file,
/var/lib/qexo/state.phext, and there is no JSON anywhere in qexo's
own machinery — the one foreign edge that speaks it (Ollama) is a
translation module, isolated and named.

There are no deployments of the old line, so nothing migrates:
state is born at `qexo config`, empty, with the neighborhood map
laid down.

Built in two passes: the map-free parts first (format, seal,
hash, GPG mechanics, the Ollama edge, the plan's pure core,
doctor's filesystem layer, the CLI, the wiring gate) with the
state commands held, then the addressing layer and the state
commands under the corrected Layer 2 map (docs/LAYER2.md v2 —
the first map was withdrawn the day it was issued because it
treated coordinates as a key-space instead of places). One
format fix landed on the way: the phext serializer now walks
the dead-reckoning path in delimiter stacks and the parser
holds the scroll-existence rule — the single-delimiter form
could not represent the homeland addresses at all. Gates:
29/29 cargo tests, 59/59 CLI battery, wiring ok, json confined
to the inference edge and one rule-stating comment.

