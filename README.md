# residency-heat

**The residency heat, as a library.** A temperature sense over one
substrate's activity trace: `Warm`, `Cooling`, `Cold`, plus the cold-cell
anomaly — a novel label arriving against flat sediment, held *without
verdict*.

Zero runtime dependencies. No `unsafe`. Deterministic.

```rust
use residency_heat::{heat, HeatConfig, Observation};

let config = HeatConfig::with_default_label("local");
let observations = vec![
    Observation::new("local", 0.50, Some(60))?,
    Observation::new("h-road-0", 0.20, Some(30))?,
    Observation::new("h-road-2", 0.95, Some(90))?,
];

let reading = heat(&observations, 8, &config);
assert_eq!(reading.state.label(), "cooling");
# Ok::<(), residency_heat::SignalError>(())
```

---

## What this crate IS

- A **pure, deterministic** function over a slice of observations and a
  window: `heat(observations, window, &config)`.
- A **hand-tuned threshold ladder** — named, documented, and overridable at
  the call site. No magic numbers in the middle of a function.
- The **cold-cell anomaly**: a label never seen before, arriving against a
  sustained-cold prefix. The state stays cold on purpose; the event is held
  and surfaced to the keeper.
- A **reading, not a verdict**: the state, a confidence (how decisively the
  state was read), and the anomaly flag.

## What this crate IS NOT

- **Not a metric of productivity.** RFC 0004 is explicit: heat is a
  temperature *sense*. A cold reading is not a judgement of worth.
- **Not a scheduler.** No eviction policy, no budget, no LRU rule. What a
  reading *means* is the caller's business.
- **Not `heat-spectral`.** That crate is graph heat diffusion (Laplacian,
  heat kernel, Fiedler value) and keeps its own job — it is the fleet-graph
  equilibration diagnostic in the guide's failure-mode table. This crate is a
  residency priority. Same word, different mechanism.
- **Not a persistence layer.** No log, no hash chain, no serde, no file
  format. Those belong to the substrate that owns the trace.

---

## The API

| item | what it is |
|---|---|
| `HeatState { Warm, Cooling, Cold }` | the temperature |
| `HeatReading { state, confidence, novel_label_detected }` | a reading: the temperature, how decisively it was read, and whether a novel label arrived against flat sediment |
| `Observation { label, quality, interval }` | one observation of a trace |
| `Observation::new(label, quality, interval)` | the checked constructor; refuses a non-finite quality with `SignalError::NonFiniteQuality` |
| `HeatThresholds` | the eight hand-tuned thresholds, with `Default` = the RFC 0004 values |
| `HeatConfig { default_label, thresholds }` | which label is "the default channel", and on which thresholds |
| `heat(observations, window, &config)` | the classification: pure, deterministic, total |
| `substrates::room_walks` | the OpenShell room adapter |
| `substrates::wardrobe` | the wardrobe adapter |

The core knows about a **signal**, never about rooms, walks, LoRAs, costumes
or timeouts.

### The signal

One observation carries three facts, and the ladder reads exactly three
criteria from a window of them:

| observation field | what the core asks | criterion |
|---|---|---|
| `label` | which channel did this arrive on? | the **default-label fraction** — how much of the window stayed home |
| `quality` | how good was this arrival? | the **quality variance** — how much the quality moves |
| `interval` | how long since the previous observation? | the **rhythm** — the coefficient of variation of the gaps |

A window is `Warm` when every judgeable criterion is on the warm side,
`Cold` when every judgeable criterion is on the cold side, and `Cooling`
when neither holds.

## The two substrates

| | room (OpenShell) | wardrobe (REPERTORY) |
|---|---|---|
| trace | `walks/2` arrival lines | costume uses |
| `label` | the road (`"local"`, `"h-road-0"`) | the costume id |
| default label | the **local road** — arrivals that never left the room's own lane | the **pinned costume** — the one the wardrobe falls back to |
| `quality` | the link quality of the arrival | how well the costume fitted the occasion |
| `interval` | the gap since the previous arrival | the gap since the previous use — recency, and the rhythm the wardrobe is kept at |

**Budget pressure is not a field, on purpose.** The RFC's rule is that
"subtext is observed, not declared": a wardrobe under pressure shows up as a
*metronomic* rhythm, and the core reads that as what it is — a cold rhythm. A
caller that wants pressure to move the reading more sharply supplies its own
thresholds; it cannot declare the pressure itself.

**Policy stays with the caller.** These adapters build a signal and nothing
else. Which reading means "evict this first" belongs to the substrate's
owner.

---

## The three design questions, answered

### 1. What is the signal?

**One signal, three fields: `label`, `quality`, `interval`.** Not two
signals and a trait.

The original classifier reads three things from a window of walks: the
variance of the link quality, the fraction of arrivals on the default road,
and the rhythm (the coefficient of variation of the inter-arrival gaps).
The anomaly rule reads a fourth: whether the last road was ever seen.

Those four questions are substrate-independent. "Which channel did this
arrive on" is a road in one substrate and a costume in the other. "How good
was it" is a link quality in one and a fit in the other. "How long since
the last one" is a timestamp gap in both. The *labels* differ; the
*questions* do not. A trait would have added a layer of indirection without
adding a single fact.

The only genuinely substrate-specific thing — the name of the default
channel — is a **caller-supplied string**, not a type: `HeatConfig::default_label`.
The room says `"local"`; the wardrobe says whatever its pinned costume is
called.

### 2. What does the OpenConstruct code lose in the extraction?

Line by line, in `crates/openshell-construct/src/residency.rs` (529 lines):

| upstream | fate |
|---|---|
| `HeatState`, `HeatReading`, `heat()`, `classify()`, `novel_road_against_cold()`, `windowed()` | **the mechanism** — comes out whole, with identical arithmetic |
| the eight threshold constants | **the mechanism** — kept verbatim, now named, documented and overridable |
| `WalkLog`, `GENESIS_CHAIN`, `append`, `verify`, `expect_chain_head`, `record_bytes` | **room plumbing** — stays behind. The hash chain is the room's tamper-evidence, not the heat's business |
| `WalkRecord`'s serde derives, `arrival_meta` | **room plumbing** — stays behind |
| `LOCAL_ROAD = "local"` | becomes `HeatConfig::default_label` — the caller's word, not the crate's |
| `road`, `link_quality`, `ts` | become `label`, `quality`, `interval` |
| the vocabulary: "walk", "road", "local", "Ensign", "room" | becomes neutral: an observation, a label, the default label, the keeper |
| the RFC's `{state, confidence}` | the oracle never implemented `confidence`; the extraction does, as a documented margin |

Two deliberate widenings: the oracle truncates an inter-arrival gap to
`u32` and `expect`s it to fit (it would panic on a gap larger than ~136
years); the extraction keeps the gap as `u64` and never panics. And the
oracle's `expect("window fits u32")` becomes a widening cast.

### 3. Hysteresis and thresholds

**There is no hysteresis, and adding one would be wrong.** RFC 0004 defines
residency heat as "a pure function over a walks window", and the original
implementation is stateless: `heat(walks, window)` reads the window and
nothing else. Inventing a previous-state parameter would change the
mechanism, break the equivalence with the original, and quietly make a
*reading* into a *verdict* — which the RFC explicitly refuses. If a caller
wants smoothing, it holds the previous reading and applies its own; the
crate does not do that behind the caller's back.

The thresholds are **kept, not re-derived**: the eight RFC 0004 numbers are
the `Default` of `HeatThresholds`, each named for what it means and
documented with its upstream origin. They are overridable at the call site
through `HeatConfig::with_thresholds`, and there is not one magic number
left in the middle of the function.

---

## Verification

The crate is measured against **the original implementation as an oracle**.

`tests/oracle/residency.rs` is a **byte-for-byte copy** of OpenConstruct's
`crates/openshell-construct/src/residency.rs` at revision
`b47ef7966134c80b48bf34b06918ca82b1943d1c` (sha256
`ee7da81b9a4333130e6697d5bcea9b8f299ac01a6886e9cdaefa1a7a88c643b2`, 529
lines). It is vendored rather than depended on because **cargo forbids a
single dependency from naming both `git` and `path`**, and the upstream
package lives in a subdirectory of a workspace repository.

Vendoring is only worth something if the copy is *provably* upstream, so it
is proved twice:

- by a test in this repository (`the_vendored_oracle_is_the_pinned_upstream_file`), and
- by the CI job `oracle-is-upstream`, which re-downloads the file from the
  pinned upstream revision and **diffs it byte-for-byte**.

Against that oracle the suite asserts:

- the original's own fixtures — warm, cooling, cold, the cold-cell anomaly,
  the known-road spike, the empty window, the windowed tail — read
  identically (`tests/ported_fixtures.rs`, `tests/differential.rs`);
- **every** window length over **every** fixture agrees;
- a **generated sweep** of 4,000 mixed traces (cold rooms, warm rooms,
  random rooms) read at every window length agrees — tens of thousands of
  comparisons, and the sweep asserts it was not vacuous (it exercised all
  three states and the anomaly);
- a **non-finite** quality agrees (the oracle propagates the NaN into the
  variance and reads the room as cooling; so does the extraction).

`tests/discrimination.rs` holds one test per state transition, each of which
**fails if the classifier is broken**: flatten the quality and the warm
reading disappears; default the roads and it disappears; metronome the
rhythm and it disappears; break any one of those on the cold side and the
cold reading disappears; shorten the prefix and the anomaly disappears;
change the window and the reading changes.

`tests/wardrobe.rs` proves the second substrate: the same core, the same
thresholds, the same anomaly, read over costume residency.

`tests/properties.rs` holds the crate's own properties: determinism, no
panic on untrusted input, a bounded and finite confidence, the absence of
`unsafe`, and the provenance of the oracle.

### Running it

```sh
cargo test --locked          # the whole suite
cargo test --locked --test differential   # the oracle comparison alone
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --all --check
bash scripts/check-zero-deps.sh   # fails if a runtime dependency appears
```

## Zero dependencies, enforced

`scripts/check-zero-deps.sh` fails if any runtime dependency appears — in
`[dependencies]`, in a target-specific table, or as a build-dependency. It
runs in CI on every push and every pull request.

The three dev-dependencies (`serde`, `serde_json`, `sha2`) exist so that
upstream's oracle file compiles **unchanged**. They are never runtime
dependencies.

## License

Apache-2.0. See `LICENSE` and `NOTICE`.

This crate is an **extraction** of OpenConstruct's residency implementation,
which is Apache-2.0, © 2025-2026 NVIDIA CORPORATION. The mechanism is
unchanged; the vocabulary is generalized, the thresholds are named and
overridable, and `confidence` is new.

## Status

**Not published.** The crate is not on crates.io, npm or rubygems, and the
pull request that carries it is open, not merged. Publishing is a separate
decision.