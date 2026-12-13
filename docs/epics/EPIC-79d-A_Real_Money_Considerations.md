# EPIC-79d-A: Real-Money Considerations (parked)

> **Status: out of scope. Reference only.** The owner decided on 2026-12-12
> that this family of crates is play money only, permanently
> ([`EPIC-79d_Adversarial_Kuhn.md`](EPIC-79d_Adversarial_Kuhn.md), Decision 9). Nothing in this document is
> planned, scheduled or recommended.

> **Why it exists.** The first draft of EPIC-79d carried real-money tiers,
> settlement and a legal gate. They were removed from the EPIC. This sub-doc
> keeps that material in one place so that (a) the play-money boundary is easy
> to hold, and (b) if anyone ever proposes crossing it, the full cost is
> already written down.

> **Caveat.** The legal sections summarise public sources for orientation.
> They were written by a non-lawyer, cover the United States only, and date
> from December 2026. They are a list of questions, not answers.

---

## 1. The boundary

Play money stays play money while all of these hold:

| Rule | What crossing it looks like |
|---|---|
| Chips cannot be bought | A chip pack, a paid top-up, a subscription that grants chips |
| Chips cannot be cashed out | Redemption for money, gift cards, crypto or goods |
| Results win nothing of monetary value | Cash or valuable prizes for a leaderboard or tournament |
| No fee is taken from play | A rake, an entry fee, a per-hand charge |
| No second currency | A "sweeps"-style coin that sits beside the free one and can be redeemed |

The last row is listed because dual-currency sweepstakes poker exists as a
commercial model and is its own legal question. It is easy to drift toward by
adding "just a prize". Any of the five reopens everything below.

### Downstream use

The crates are MIT OR Apache-2.0. Someone else may build a real-money product
on them, and the licence permits it. Two cheap protections:

- The `pkkuhn` README states plainly what the crate claims (a play-money
  result that survives a cheating opponent) and what it does not (fitness for
  money; independent review, until one happens).
- `SECURITY.md` says the same, so a report that assumes money is at risk is
  triaged against the stated claim.

---

## 2. What real money would add

Each subsection is the difference against the play-money EPIC.

### 2.1 More tiers and harder gates

The play-money EPIC has two levels, Study and Adversarial. Money adds two:

| Tier | At risk | Gate |
|---|---|---|
| T2 | Capped test value among invited parties | External review complete, findings closed |
| T3 | Real money, public | T2 soak period, legal opinion per jurisdiction, operator obligations met |

Stake caps start low and rise on a schedule, not on confidence.

### 2.2 Settlement

A scorekeeper becomes something that holds funds and pays out.

- **Escrow arbiter (EPIC-79 topology #4).** A service holds both stakes and
  pays on a verified log. Trusted for custody and liveness, not for fairness.
  Simple to build. The custodian is a regulated role.
- **State channel with on-chain adjudication (topology #5).** Stakes sit in a
  contract; play is off-chain; the contract replays a disputed step. No
  custodian, but the contract must be reviewed too.

Either way the interface is `open(stakes)`, `submit(log)`, `claim_timeout`,
`payout`, and each seat locks its maximum session exposure plus a penalty
deposit before the first key share.

### 2.3 Curve choice becomes a settlement choice

An on-chain arbiter must verify a Schnorr proof, a Chaum–Pedersen proof and
one shuffle round on that chain. Pallas has no EVM precompile, so `pkmental`'s
current group would be costly to verify there. Choosing topology #5 fixes the
group, which today is an open ADR in EPIC-79a Phase 0. The practical design is
a single-step dispute: the challenger points at one failing step and the
contract checks only that step, though deriving a Fiat–Shamir challenge still
means hashing the whole transcript on-chain.

### 2.4 Abort economics change sign

With play chips, the weakness is that penalties barely hurt. With money the
weakness flips:

- Penalty deposits now deter, so the abort rule finally has teeth.
- A relay or arbiter that censors a seat's message and then awards a timeout
  is no longer a nuisance. It is theft, and signed receipts only prove it
  afterwards.
- Griefing (voiding hands before the deal) ties up the other party's funds.

Kaleidoscope and Royale are the peer-reviewed treatments of penalties and
payment; the abort matrix would have to be checked against them line by line.

### 2.5 Review becomes mandatory

- External review is a gate, not an option. Scope: `pkmental`'s crypto, the
  `pkkuhn` protocol and abort logic, and the arbiter or contract.
- A bug bounty that pays.
- An incident plan that covers funds: how play stops, how open sessions
  settle, who can freeze what.

### 2.6 The attacker changes

- Motivation rises with the pot. The targeted remote-access campaign recorded
  in EPIC-90 was aimed at high-stakes players for exactly that reason.
- Variable-time arithmetic on secret scalars stops being a documented
  position and becomes something to fix.
- Release signing, reproducible builds and update-channel integrity become
  part of the security claim.

### 2.7 Kuhn stops making sense

Kuhn is solved. At equilibrium the first seat loses 1/18 of a unit per hand,
and anyone can play perfectly from a lookup table. For play money that is
useful: a bot's play can be scored against a known optimum. For real money it
means the game has no point beyond being a pilot, and the first real product
would be hold'em, which needs the 52-card shuffle argument (EPIC-79a Phase 3).

---

## 3. Legal and regulatory

### What the public sources say (United States)

- Regulated real-money online poker is live in six states: Nevada, Delaware,
  New Jersey, Pennsylvania, West Virginia and Michigan. Trackers that count
  states with a law passed but no site launched reach as many as nine.
- Regulation is by state, not federal.
- The federal payments statute (UIGEA) does not define illegal gambling; it
  relies on state definitions. Its intrastate exception requires, among other
  things, that the bet be made and received in the same state and comply with
  that state's law.
- Most states use a dominant-factor test (skill versus chance) to decide
  whether a game is gambling. A federal district court once held that Texas
  hold'em is predominantly skill; the appeals court reversed on the ground
  that the question did not matter for the statute at issue.
- In the usual peer-to-peer model the operator hosts the game, collects each
  player's stake and takes a fee. Players compete with each other, not the house.

### Why "no dealer" does not obviously help

A dealerless protocol removes the party who shuffles and deals. It does not
remove the party who holds stakes, takes payments or pays winners. Under the
escrow topology that party plainly exists. Under the on-chain topology the
question becomes who deployed and operates the contract and the relay. Whether
either arrangement counts as operating a gambling business is the central
question for counsel.

### Obligations that typically come with a licence

To be confirmed by counsel for each jurisdiction; listed so the size of the
commitment is visible:

- Identity verification and age checks.
- Location checks, so play happens only where it is permitted.
- Anti-money-laundering monitoring. Deliberately losing to a counterparty
  ("chip dumping") is a way to move money, and heads-up play is the easiest
  place to do it.
- Responsible-gambling controls: limits, self-exclusion, cooling-off.
- Tax reporting and record retention.
- Segregation of player funds.

### Questions for counsel, if this is ever reopened

1. In each target jurisdiction, is heads-up poker for money gambling, and is
   offering software for it "operating"?
2. Who is the operator under the escrow topology? Under the on-chain topology?
3. Does publishing open-source code that others deploy for money create
   exposure for the author?
4. Which of the obligations above apply, and to whom?
5. Do prizes, entry fees or a redeemable second currency change the answer for
   an otherwise free game?
6. What changes outside the United States?

---

## 4. If the decision were reversed: what carries over

The play-money design was written so that reopening would not be a rewrite.

| Carries over unchanged | Would have to change |
|---|---|
| Seat kernel and message set | Group choice, if adjudication is on-chain |
| `verify_log` as a pure fold (an arbiter can run the same build) | Scorekeeper → custody and payout |
| Abort matrix structure and timeouts | Penalties: deposits, amounts, who holds them |
| Doubly signed session balances | Review: optional → mandatory, wider scope |
| Identity keys and freshness binding | Identity: a key → a verified person |
| 128-round shuffle floor, hedged nonces, point validation | Timing position: documented → fixed |

The long poles would be outside the repository: the legal opinion, the
licence or licences, and the external review.

---

## 5. References

- [`EPIC-79d_Adversarial_Kuhn.md`](EPIC-79d_Adversarial_Kuhn.md) — the play-money EPIC this document sits under.
- EPIC-79 (Non-Goals; risk 2, "settlement is separate from dealing") and EPIC-90, in `pkcore/docs/epics/`.
- David, Dowsley & Larangeira, *Kaleidoscope* (FC 2018). <https://eprint.iacr.org/2017/899>
- David, Dowsley & Larangeira, *ROYALE* (FC 2019). <https://eprint.iacr.org/2018/157>
- PokerNews, US poker legislation map (2026). <https://www.pokernews.com/us-poker-map/>
- Pokerfuse, US online poker overview (2026). <https://pokerfuse.com/online-poker/united-states/>
- *Better Good Than Lucky* (Wash. U. Law Review, 2024). <https://wustllawreview.org/2024/07/01/better-good-than-lucky-a-legal-analysis-of-poker-as-a-skill-game-in-a-changing-gambling-climate/>
- CRS, *UIGEA and Its Implementing Regulations* (2012). <https://www.everycrsreport.com/files/20120410_RS22749_8998f8f25d20bbaeed220db81142a8cfcdb4d8f6.html>
- Frey & Boss, *Hold 'Em or Draw* (BNA White Collar Crime Report, 2011). <https://www.cozen.com/admin/files/publications/Boss-WCCR_3-11-11.pdf>
- Hinckley Allen note on *United States v. DiCristina*. <https://www.hinckleyallen.com/?p=3284>

---

## 6. Verification

1. Nothing was built or tested for this document.
2. The legal summary rests on the public sources listed above, read on
   2026-12-12. Several are secondary or trade sources; two are more than a
   decade old. None was checked against statute text.
3. The obligations list in §3 is a general expectation, not a finding for any
   jurisdiction.
4. The "no EVM precompile for Pallas" statement is from general knowledge, not
   a fresh check.
5. The settlement designs in §2.2–2.3 are sketches. They were not checked
   against Kaleidoscope or Royale.
