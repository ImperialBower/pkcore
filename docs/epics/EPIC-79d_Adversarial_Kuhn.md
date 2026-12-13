# EPIC-79d: Adversarial Play-Money Kuhn (ANTE)

> **One-line:** Take the dealerless Kuhn hand that `pkkuhn-mental` teaches and
> define everything that must exist before two parties who do not trust each
> other — one of whom may be trying to cheat — can play it for play money and
> have the result mean something: production cryptography, a real two-machine
> protocol, an abort rule, a scorekeeper, and adversarial testing.

> **Scope decision (owner, 2026-12-12): play money only, permanently.** No
> cash stakes, no cash-out, no purchasable chips, no prizes of monetary value.
> "Stakes" in this document means play chips, rating and standing. This
> replaces the earlier draft (`EPIC-79d_Real_Stakes_Kuhn.md`), which carried
> real-money tiers, escrow and a legal gate; all three are removed.

> **Crate decision (owner, 2026-12-12): the adversarial code is a separate
> crate** (Decision 2).

> **Numbering.** Drafted 2026-12-12 against `pkkuhn-mental` @ `8158b5f`,
> `pkmental` @ `ac72bc1` and pkcore `main` (crate 0.23.1). 79, 79a and 79b
> exist in `pkcore/docs/epics/`; 79c was superseded by EPIC-82. 79d was
> checked free on 2026-12-12 and claimed in `docs/epics/` on 2026-12-13.
> This pkcore copy is canonical. A copy also sits in `pkkuhn-mental/docs/`,
> because Phase 1 is work on that crate.

> **Relationship to EPIC-79 / 79a.** EPIC-79's v1 is "play-money or
> social-trust", and its Phase 6 parks dropout recovery. EPIC-79a hardens the
> crypto backend. This EPIC is the slice in between, cut as small as it can
> be: **Kuhn poker as the adversarial pilot for the EPIC-79 spine.** It does
> not repeat 79a's work; it depends on it and adds what 79a leaves out.

---

## 1. Context

### What the warning says today

`pkkuhn-mental`'s README says: *"Deliberately insecure below module 9. Tiny
numbers, a toy hash, no constant time. Module 9 uses a real curve but is
unreviewed. Never use any of it for real stakes."* Every clause is accurate:

| Layer | Why it cannot face an adversary today |
|---|---|
| Modules 0–8 (toy group) | `P = 467`, `Q = 233`: a secret key falls to at most 233 multiplications. `ToyHash` is FNV-1a plus a finalizer. No subgroup checks. Insecure by design, and it must stay that way to stay inspectable. |
| Module 9 (Pallas) | Real group, but: 40-round Fiat–Shamir shuffle, un-hedged nonces (`Fr::rand`), card points with known logs, variable-time arithmetic, no review. |
| `MentalKuhn::play_hand` | One function holds both seats' secrets (`Seats<C>`). There is no second machine, no message, no signature, no clock. |
| `Event` / `HandRecord` | The log records who did what but carries no keys, decks, tokens or proofs, so nobody can re-verify a hand afterwards. |
| Score | Payoff is an `[i32; 2]` returned to the caller. Nothing records it or ties it to a player. |

With the scope decision, "never use it for real stakes" stays literally true
for every crate in this family. What this EPIC delivers is a different, narrower
claim: *a play-money result from this table is trustworthy even if the other
seat tried to cheat.*

### What an adversary adds beyond "real crypto"

Mental poker makes the *cards* trustless. A result that means something needs
four more things:

1. **Someone on the other side.** Two processes, two key stores, a channel
   between them, and a log both sign.
2. **An answer to "what if they stop responding?"** With a 2-of-2 key either
   seat can freeze the hand. A seat about to lose will.
3. **A scorekeeper** that records the result on the strength of the log alone
   and cannot be talked into a different one.
4. **A reason for a stranger to believe all of the above**: a written threat
   model and tests written by people (and bots) trying to break it.

### Why Kuhn is the right pilot

- **Every adversarial problem appears.** Private deal, a card that is never
  opened, betting, fold-without-reveal, showdown, abort, score.
- **The state space is enumerable.** 6 deals × 5 terminal histories = 30
  complete hands. The abort matrix (§5, Phase 4) is a dozen steps × 2 seats.
  Both can be tested exhaustively, not sampled.
- **The deck is 3 cards.** That makes a 128-round cut-and-choose shuffle proof
  small (Decision 4), so the pilot does not wait on Bayer–Groth.
- **The game is solved, which helps here.** pkcore ships the equilibrium
  (`KuhnStrategy::gto`, `src/games/kuhn.rs:664` in 0.23.1) and a CFR trainer
  with an exploitability measure. A bot's play at this table can be scored
  against a known optimum, so the table doubles as a measurement fixture.

Kuhn remains a pilot. Its job is to prove the protocol, abort and scorekeeping
machinery before the same machinery carries hold'em over `pkmental`.

---

## 2. Status

Nothing in this EPIC is built. Rows marked **Exists** describe code in a
sibling repo that this EPIC consumes.

| Component | Status |
|---|---|
| Kuhn hand over a `KuhnCrypto` seam, toy and Pallas (`pkkuhn-mental` m8, m9) | **Exists** (study quality) |
| Threshold ElGamal, Schnorr, Chaum–Pedersen, context binding, `VerifiedToken` (`pkmental`) | **Exists** (unreviewed) |
| Signed hash-chained envelope (`pkmental::SignedEvent`) + `Wire` | **Exists** (in-process only) |
| Play-money boundary (Decision 9) | **Decided** |
| Crate home: new sibling crate `pkkuhn` (Decision 2) | **Decided**; crate not yet created |
| Threat model document | Not started |
| Study-crate repairs and firewall (Phase 1) | Not started (findings in `pkkuhn-mental-evaluation.md`) |
| 128-bit non-interactive shuffle soundness | Not started |
| Hedged nonces, point validation, timing position | Not started (overlaps EPIC-79a Phase 4) |
| Two-seat protocol kernel + `verify_log` | Not started |
| `RelayCoordinator` (topology #3) | Not started (EPIC-79 Phase 2) |
| Abort matrix, timeouts, forfeiture | Not started (EPIC-79 risk 1) |
| Scorekeeper: play-chip ledger, rating, stall record | Not started |
| Fuzzing, mutation tests, test vectors, open attack table | Not started |
| External review | Optional — **decision pending** (Decision 10) |

---

## 3. Goals and Non-Goals

### Goals

- A dealerless Kuhn table that two mutually distrusting machines can play
  over a network, where every hand produces a log a third party can verify
  from bytes alone.
- A defined outcome for every way either seat can stall, cheat or vanish.
- Play-chip results and ratings computed as a pure function of verified logs.
- Faults that name their author, so a cheating attempt becomes evidence.
- Reuse: the protocol kernel, abort machinery and scorekeeper interface are
  written so hold'em over `pkmental` inherits them.

### Non-Goals

- **Real money in any form.** No cash stakes, cash-out, purchasable chips or
  prizes of monetary value. Owner decision, permanent (Decision 9). No escrow,
  no payment rails, no on-chain settlement.
- **Hardening modules 0–8.** They stay toy forever (Decision 1).
- **More than two seats.** Collusion against a third player, side pots and
  multi-seat dropout belong to the hold'em follow-on.
- **Endpoint compromise.** A seat's own machine must show it its card. Malware
  on that machine is EPIC-90's subject (detection), not this one's.
- **Post-quantum security.** Inherits EPIC-79 risk 4: card secrecy must last
  one hand; archived logs are the residual exposure.

---

## 4. Decisions

| # | Decision | Status |
|---|---|---|
| 1 | The study modules never become adversarial-grade code. The production path is separate and may not import them. | Recommended |
| 2 | The production path lives in a new sibling crate (working name `pkkuhn`), not behind a feature in `pkkuhn-mental`. | **Decided** (owner, 2026-12-12) |
| 3 | Production card crypto is `pkmental`'s `ElGamalCrypto` behind `CardCrypto`, not module 9. | Recommended |
| 4 | The pilot uses cut-and-choose at ≥ 128 rounds; Bayer–Groth is not on the pilot's critical path. | Recommended |
| 5 | Group and library choice is inherited from the EPIC-79a Phase 0 ADR, with one added input (timing). | **Pending** (79a) |
| 6 | Two levels, Study and Adversarial; the README claim changes only at the gate between them. | Recommended |
| 7 | The relay is also the scorekeeper (EPIC-79 topology #3). | Recommended |
| 8 | Abort principle: a stall never beats the best legal continuation. | Recommended |
| 9 | Play money only, permanently. | **Decided** (owner, 2026-12-12) |
| 10 | External review is not a gate; whether to commission one is open. | **Pending** |

**1 — Study modules stay toy.** The toy group is the teaching instrument: a
learner checks `g^s = t · h^c` by hand. Any change that made it safe would make
it uninspectable. `CLAUDE.md` already says "do not harden them".

**2 — A separate crate.** Decided by the owner. A reviewer receives a crate
with no toy code in it, and a learner is never one feature flag from believing
the toy is safe. This mirrors EPIC-79a's rule that `mp-toy` is "dev-dependency
at most, never in `src/`". `pkkuhn-mental` becomes the executable specification
and differential oracle for `pkkuhn` (dev-dependency only). The rejected
alternative was a feature inside `pkkuhn-mental`. The crate name is still a
working name.

Consequences that follow from the decision:
- `pkkuhn` has its own README claim, CI, `deny.toml` and release line.
- `pkkuhn/src` may depend on `pkcore` and `pkmental` only; a CI check fails the
  build if `pkkuhn-mental` appears outside `[dev-dependencies]`.
- `pkkuhn-mental` needs no new feature flags and keeps `default = []`.

**3 — `pkmental`, not module 9.** Module 9 is a reading exercise that
re-implements, in 640 lines, what `pkmental` already has with context binding
(`Binding`, `src/binding.rs:49`; `RevealCtx`, `:121`), a `VerifiedToken` type
that makes unverified unmasking a compile error, `zeroize`, `forbid(unsafe)`
and 13 cross-context replay tests. Hardening two copies doubles the work.
Module 9 keeps its warning.

**4 — 128 rounds of cut-and-choose for three cards.** Fiat–Shamir lets a
prover retry offline, and for a three-move proof the soundness loss is linear
in the number of hash queries. A `2^-40` error therefore costs about `2^40`
hashes to exploit, which is feasible. `pkmental::ROUNDS = 40`
(`src/crypto/shuffle.rs:33`) and `Shuffle::ROUNDS = 40`
(`pkkuhn-mental/src/m7_shuffle.rs:118`) are both too low for a non-interactive
proof facing a motivated cheater. For 52 cards the fix is Bayer–Groth
(EPIC-79a Phase 3): `pkmental` measured 224,898 B per shuffle at 40 rounds.
For 3 cards the arithmetic is different: a round is about 0.3 KB (three
ciphertexts at 64 B plus three 32 B scalars and a permutation), so 128 rounds
is roughly 38 KB per shuffle — an estimate from element sizes, to be measured.
The round count becomes a verifier-side parameter with a floor of 128.

**5 — Group and library.** Still the open ADR from EPIC-79a Phase 0. An
adversarial table adds one input: *timing.* arkworks' scalar multiplication
branches on secret bits and has no side-channel protection (arkworks `algebra`
issue #826). Either move the secret-scalar operations to a constant-time
implementation, or write down why per-hand keys make the leak unexploitable.
(The earlier draft's second input, on-chain verifiability, is gone with the
money.)

**6 — Two levels.**

| Level | What a result means | Gate to enter |
|---|---|---|
| Study | Nothing; inspectable toy | Today (`pkkuhn-mental`, permanently) |
| Adversarial | A play-money result that holds even if the other seat cheated | Phases 1–6 complete (`pkkuhn`) |

The `pkkuhn` README makes the Adversarial claim only after the gate, and says
"unreviewed" beside it until Decision 10 is exercised.

**7 — Relay as scorekeeper.** One service orders events, issues signed
receipts, runs `verify_log` on each finished hand and keeps the ledger. It is
trusted for liveness and for remembering the score. It cannot see cards or
forge a result, because every entry it records is backed by a log anyone can
re-verify. No custody exists, so there is nothing to steal.

**8 — Abort principle.** Three rules, applied to every protocol step:
1. Before any seat has private information, a stall voids the hand.
2. After that, a stall costs the stalling seat at least as much as its worst
   legal continuation would, so stopping is never better than playing.
3. A *provable* fault (a proof that fails verification, signed by its author)
   costs strictly more than a stall.

Costs are play chips, rating and a public stall-and-fault record. See Risk 1
for how much weight that can bear.

**9 — Play money only.** Decided by the owner. Recorded here so later EPICs
do not reopen it by accident: chips cannot be bought, cashed out or exchanged
for anything of monetary value. If that ever changed, settlement and legal
review would return as prerequisites; neither is designed here. What crossing
the line would cost is parked in [`EPIC-79d-A_Real_Money_Considerations.md`](EPIC-79d-A_Real_Money_Considerations.md).

**10 — Review.** With no money at risk an external audit is not a
prerequisite. Options: none; an informal read by someone with protocol
experience; a paid engagement on `pkmental`'s crypto alone. Until one happens
the README says so.

---

## 5. Architecture and phases

### The shape

```
pkkuhn-mental   (study; unchanged role)        ── dev-dependency, oracle ──┐
                                                                            ▼
pkcore          KuhnState / KuhnAction / payoff ───────────────▶  pkkuhn  (NEW)
pkmental        CardCrypto / ElGamalCrypto / SignedEvent / Wire ─▶   seat kernel
                                                                     verify_log
                                                                     abort rules
                                                                        │
                                   RelayCoordinator + scorekeeper ◀─────┘
```

`pkkuhn` follows the house kernel rules: a pure core with no I/O. A seat is a
state machine, `Seat::handle(event) -> Vec<Outgoing>`; the network, the clock
and the key store live in the shell. `verify_log` is a pure fold over the
signed log and returns the outcome or the first fault with its author.

### Phase 0 — Threat model and open decisions

- [ ] `docs/THREAT_MODEL.md`: assets (card secrecy for one hand, deck
      integrity, result integrity, liveness, the ledger), adversaries
      (opponent, relay, network), and explicit exclusions (endpoint, quantum,
      money).
- [ ] Resolve Decision 5 and record it as an ADR.
- [ ] Create the `pkkuhn` repository (Decision 2) with the firewall check in CI
      from the first commit.

**Acceptance:** threat model and ADR committed; empty `pkkuhn` crate builds
with the firewall check green.

### Phase 1 — Repair the specification, build the firewall (`pkkuhn-mental`)

The study crate becomes the oracle `pkkuhn` is tested against, so it must be right.

- [ ] Fix `ToyRng::next_u64` output width (`src/toy.rs:77`); test that both
      `ShuffleCheater` branches run.
- [ ] Correct the 40-round claims (`src/m7_shuffle.rs:117`,
      `docs/LESSON_PLAN.md:95`): 40 is expensive to grind, not safe.
- [ ] Add the subgroup lesson: an aha test for the `token · (P − 1)` forgery,
      then the `x^Q == 1` check.
- [ ] Remove the panics (`deal_private` for `seat ≥ 2`, `Group::order(0)`).
- [ ] Give `Event` payloads so a toy `verify_log` can exist as the reference
      for the real one.

**Acceptance:** `make ayce` green; each fix has a test that fails without it.

### Phase 2 — Production card layer for a 3-card deck (`pkmental`)

Depends on EPIC-79a Phases 1 and 4. Items marked † are already listed there.

- [ ] **Deck spec.** `pkmental` encodes `DECK_ARRAY[i]` as `G·(i+1)`
      (`src/encode.rs`). Kuhn needs three encodings and a `decode` that rejects
      the other 49. Decide: a 3-card subset of the 52, or a `DeckSpec` parameter.
- [ ] **Encoding.** † Hash-to-curve card points with domain-separated labels,
      replacing known-log points. No concrete attack on known logs is claimed
      here; this removes the algebraic relations (`K = J + Q`) as defence in depth.
- [ ] **Shuffle soundness.** Round count as a parameter; verifier floor of 128;
      a test that a proof with fewer rounds is rejected. Measure proof size.
- [ ] **Hedged nonces.** † `SchnorrProof::prove` and the DLEQ prover draw
      `Fr::rand(rng)` (`src/crypto/sigma.rs:76`, `:124`). Derive nonces from
      fresh randomness, the secret and the transcript.
- [ ] **Randomness.** The production path takes entropy from the OS only. No
      seeded RNG type is reachable from `pkkuhn/src`.
- [ ] **Point validation.** `Wire` deserializes with arkworks' checked
      `deserialize_compressed`. Add explicit rejection of the identity where it
      is never legitimate: a public key, an aggregate key, a reveal token, and
      `c1` of any card after the first shuffle.
- [ ] **Timing position** (Decision 5): constant-time secret-scalar
      operations, or a written argument.
- [ ] **Transcript audit.** † One document listing every challenge derivation
      and every field it binds.

**Acceptance:** `pkkuhn-mental`'s module 8 hand runs unchanged on the
`pkmental` backend through an adapter; every attack `pkkuhn-mental` teaches
(rogue key, lying token, Frozen Heart, nonce reuse, fake shuffle, short proof,
cross-context replay) has a test against the production backend that fails if
the defence is removed.

### Phase 3 — Two seats, two machines, one verifiable log (`pkkuhn`)

- [ ] **Seat kernel.** A `Seat` holds one secret. `Seats<C>` with both secrets
      does not exist in this crate. Pure, `no_std`-capable, wasm-buildable.
- [ ] **Messages.** Reuse `pkmental::EventPayload` (`src/event.rs:52`) with
      `A = KuhnAction`; every public value travels in the log.
- [ ] **Identity.** A long-lived Ed25519 key per player signs envelopes;
      per-hand ElGamal shares are bound to it and to `(table, hand, seat)`.
      The same key is what a rating and a stall record attach to.
- [ ] **Freshness.** `Binding` carries two `u64`s. Derive `table_id` from both
      identity keys and a nonce from each seat, so an old session cannot be
      replayed to the scorekeeper.
- [ ] **Mutual acknowledgement.** Each event chains to the head it saw, so the
      log both seats hold is one both signed.
- [ ] **`verify_log`.** Pure fold: envelope signatures, chain, turn order,
      every proof, card opening, payoff via `KuhnState::payoff`. Returns
      `Outcome` or `Fault { author, step, reason }`.
- [ ] **Betting.** Retire the hand-written `KuhnBetting` tables in favour of a
      card-free betting kernel in pkcore, or pin them with an exhaustive
      equivalence test against `KuhnState` (30 cases).
- [ ] **`RelayCoordinator`** (EPIC-79 topology #3): a fan-out that orders
      events, checks the author's signature and issues signed receipts.
- [ ] **Limits.** Maximum message size, fixed proof counts, bounded
      verification work per event.

**Acceptance:** two OS processes play all 30 complete hands over the relay; a
third process that only reads the log reproduces each payoff; flipping any
byte of any event yields a `Fault` naming the author.

### Phase 4 — Abort, timeout, forfeiture

The exchange of deal tokens is not atomic. The seat that receives its token
first can look at its card and then refuse to send the other. That is the
selective-abort attack, and cryptography alone does not close it.

- [ ] **Abort matrix.** For every protocol step and each seat: what a stall
      does, what a provable fault does. Draft, to be worked through:

| Step | Private info exists? | Stall | Provable fault |
|---|---|---|---|
| Session open | No | Table does not open | — |
| Key share | No | Hand void | Hand forfeit + fault recorded |
| Shuffle (each seat) | No | Hand void | Hand forfeit + fault recorded |
| Deal token | **From the first token on** | Forfeit (rule 2) | Forfeit + fault recorded |
| Betting action | Yes | Treated as fold | Forfeit + fault recorded |
| Showdown token | Yes | Forfeit the pot | Forfeit + fault recorded |

- [ ] **Clock.** Timeouts use the relay's signed receipts as the time source.
- [ ] **Attribution.** "They never sent it" versus "I sent it" is settled by
      the receipt: a message counts when the relay has it.
- [ ] **Griefing bound.** Voiding before the deal is free, so repeated voids
      close the session and count on the stall record.
- [ ] **Position fairness.** The first seat is at −1/18 per hand at
      equilibrium; seats alternate and a session is an even number of hands.

**Acceptance:** every cell of the matrix has a test; for each stall point, a
test shows the stalling seat's result is no better than its best legal line.

### Phase 5 — Scorekeeping

- [ ] **Ledger.** Play-chip balance per identity key, updated only from
      verified logs. Every entry references the log head that justifies it.
- [ ] **Session accounting.** After each hand both seats sign the running
      balance; the last doubly signed balance stands if the session ends early.
- [ ] **Record.** Per identity: hands played, stalls, voids, provable faults.
      Public, because with play chips this record is the deterrent.
- [ ] **Rating.** A rating derived from results; for bots, optionally a
      distance-from-equilibrium measure using pkcore's Kuhn solution.
- [ ] **Re-verification.** Anyone can download the logs and recompute the
      whole ledger.

**Acceptance:** recomputing the ledger from stored logs on a clean machine
reproduces every balance and every record; a session of N hands produces the
same balances whether it ends normally, by timeout at any step, or by a fault.

### Phase 6 — Assurance and operations

- [ ] **Exhaustive state coverage** of the 30 hands and the abort matrix.
- [ ] **Differential tests**: the same seeded hand on the toy backend and the
      production backend agrees on every public outcome.
- [ ] **Fuzzing** of every deserializer and of `verify_log` (`cargo-fuzz`).
- [ ] **Mutation testing** over `pkkuhn` and the `pkmental` verifiers; every
      surviving mutant in a verifier is triaged.
- [ ] **Test vectors** committed for each proof type.
- [ ] **Secrets hygiene.** Identity-key storage; nothing secret in logs or
      crash output (`SecretKey`'s redacting `Debug` is the pattern).
- [ ] **Versioning.** A way to retire a protocol version
      (`PROTOCOL_VERSION`, `src/binding.rs:27`).
- [ ] **Open attack table.** A public table anyone may attack, bots included,
      with a published list of faults found and fixed.

**Acceptance (the Adversarial gate):** fuzz targets clean for a committed
duration; the open table has run for a committed period with every fault
explained; the `pkkuhn` README states the claim, its limits and its review
status.

---

## 6. Files

| Repo | File | Change |
|---|---|---|
| `pkkuhn-mental` | `src/toy.rs` | Full-width `ToyRng` output |
| `pkkuhn-mental` | `src/m7_shuffle.rs`, `docs/LESSON_PLAN.md` | Round-count wording; both cheater branches tested |
| `pkkuhn-mental` | `src/m5_sigma.rs`, `src/m6_fiat_shamir.rs` | Subgroup lesson and check |
| `pkkuhn-mental` | `src/m8_kuhn_hand.rs` | Panic removal; `Event` payloads; toy `verify_log` |
| `pkmental` | `src/crypto/shuffle.rs` | `ROUNDS` becomes a parameter with a verifier floor |
| `pkmental` | `src/crypto/sigma.rs` | Hedged nonces |
| `pkmental` | `src/encode.rs` | Deck spec; hash-to-curve encodings |
| `pkmental` | `src/wire.rs`, `src/crypto/elgamal.rs` | Identity rejection |
| `pkmental` | `src/coordinator/relay.rs` (new) | `RelayCoordinator` |
| `pkmental` | `docs/TRANSCRIPTS.md` (new) | Challenge-derivation audit |
| `pkkuhn` (new) | `src/seat.rs`, `src/verify.rs`, `src/abort.rs`, `src/session.rs` | Seat kernel, `verify_log`, abort rules, balances |
| `pkkuhn` (new) | `src/ledger.rs` | Play-chip ledger, record, rating |
| `pkkuhn` (new) | `docs/THREAT_MODEL.md`, `docs/ABORT_MATRIX.md` | Phase 0 and Phase 4 documents |
| `pkkuhn` (new) | `tests/all_hands.rs`, `tests/abort_matrix.rs`, `fuzz/` | Exhaustive and adversarial tests |
| pkcore | `src/games/kuhn.rs` | Optional: card-free betting kernel so `KuhnState` is not needed before showdown |

---

## 7. Risks

1. **Play chips deter weakly.** Rule 2 makes a stall no better than playing
   *in chips*, but chips are free and a new identity key costs nothing. A
   player can abort, discard the identity and start again. The deterrent is
   the record attached to a long-lived identity, so its strength depends on
   identities being worth keeping: tables that require history, ratings that
   take time to earn. This is a design limit of play money, not a defect to
   fix.
2. **The relay is a trust point for liveness.** It can censor a seat's
   message and then record a timeout against it. Signed receipts make that
   provable after the fact, not impossible.
3. **Composition.** The primitives are textbook; the composition is new and
   unreviewed. Peer-reviewed designs with penalties exist (Kaleidoscope,
   Royale) and should be read against the abort matrix before it is frozen,
   even though their penalties are monetary.
4. **Endpoint.** A seat's machine displays its card. Nothing here protects a
   compromised endpoint (EPIC-90).
5. **Timing.** Variable-time arithmetic on secret scalars (Decision 5).
6. **Library drift.** arkworks 0.6 pins `rand_core` 0.6 while pkcore uses
   `rand` 0.10; an unaudited Bayer–Groth crate (`ziffle` 0.1.0) now exists and
   should enter the EPIC-79a Phase 0 survey alongside Geometry's.
7. **Scope creep toward hold'em.** The pilot is worth doing only if it stays
   small. Anything that needs 52 cards or a third seat is out.

---

## 8. Size and shape

Rough:

- Phases 1–2: small. Mostly known defects and work 79a already lists.
- Phases 3–4: the bulk of the engineering. The seat kernel and `verify_log`
  are modest; the abort matrix is where the thinking goes.
- Phase 5: small. A ledger over verified logs.
- Phase 6: steady background work; the open table runs as long as it is useful.

With money out of scope there are no outside long poles: no legal memo, no
mandatory audit, no settlement system.

---

## 9. Dependencies

- **EPIC-79** — design spine; this EPIC pulls its dropout work forward for the
  smallest game and stays inside its play-money v1.
- **EPIC-79a** — Phases 0, 1 and 4 are prerequisites for Phase 2 here.
- **EPIC-82 / EPIC-84** — betting kernel and sealed table; relevant to the
  card-free betting option in Phase 3.
- **EPIC-90** — the endpoint floor.
- **`pkkuhn-mental-evaluation.md`** (2026-12-12) — source of the Phase 1 items. Not committed to this repo.
- **[`EPIC-79d-A_Real_Money_Considerations.md`](EPIC-79d-A_Real_Money_Considerations.md)** — parked sub-doc: the
  play-money boundary and everything real money would add. Reference only.

---

## 10. References

- Barnett & Smart, *Mental Poker Revisited* (IMACC 2003). <https://doi.org/10.1007/978-3-540-40974-8_29>
- Bayer & Groth, *Efficient Zero-Knowledge Argument for Correctness of a Shuffle* (EUROCRYPT 2012).
- David, Dowsley & Larangeira, *Kaleidoscope* (FC 2018) — abort handling with penalties. <https://eprint.iacr.org/2017/899>
- David, Dowsley & Larangeira, *ROYALE* (FC 2019). <https://eprint.iacr.org/2018/157>
- Attema, *Compressed Σ-Protocol Theory* (thesis, Leiden) — Fiat–Shamir loss for three-round proofs is linear in random-oracle queries. <https://scholarlypublications.universiteitleiden.nl/access/item%3A3619605/download>
- arkworks `algebra` issue #826 — no side-channel protection in curve arithmetic. <https://www.github.com/arkworks-rs/algebra/issues/826>
- `ziffle` — Bayer–Groth mental-poker crate, `no_std`, unaudited. <https://docs.rs/ziffle/latest/ziffle/>
- Resettable-randomness witness recovery (ePrint 2026/1036), as cited in EPIC-79a. <https://eprint.iacr.org/2026/1036>

---

## 11. Verification

This deliverable is a design document; nothing was built for it.

1. Symbols cited were read in source on 2026-12-12:
   `Shuffle::ROUNDS` (`pkkuhn-mental/src/m7_shuffle.rs:118`),
   `ToyRng::next_u64` (`src/toy.rs:77`), `Event` (`src/m8_kuhn_hand.rs:376`),
   `pkmental::ROUNDS` (`src/crypto/shuffle.rs:33`), `Binding` (`src/binding.rs:49`),
   `RevealCtx` (`:121`), `PROTOCOL_VERSION` (`:27`), `EventPayload`
   (`src/event.rs:52`), `SignedEvent` (`:98`), nonce draws
   (`src/crypto/sigma.rs:76`, `:124`), `KuhnStrategy::gto`
   (`pkcore 0.23.1 src/games/kuhn.rs:664`).
2. The 224,898 B shuffle size is `pkmental`'s own measurement
   (`docs/EPIC-79_Mental_Poker_Progress.md`), not re-measured.
3. The 38 KB figure for a 128-round, 3-card proof is arithmetic on element
   sizes, not a measurement.
4. The Phase 1 defects were reproduced by running `pkkuhn-mental` (see the
   evaluation document). `pkmental` was read, not built, for this EPIC.
5. The abort matrix is a draft. It has not been checked against Kaleidoscope
   or Royale.

### Exit criteria (the decision gate)

This EPIC is ready to start when the owner has:

1. Accepted or changed Decisions 1, 3, 4, 6, 7 and 8.
2. Resolved Decision 5 (group, with EPIC-79a). Decisions 2 and 9 are already
   made.
3. Decided whether any external review is wanted (Decision 10); "none" is a
   valid answer.
