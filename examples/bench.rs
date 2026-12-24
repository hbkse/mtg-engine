//! Timings of the operations clients perform most, on a few representative
//! positions. Run in release mode:
//!
//! ```text
//! cargo run --release --example bench            # every benchmark
//! cargo run --release --example bench -- clone   # those whose name contains "clone"
//! ```
//!
//! Each line is the time of one operation (the fastest batch's mean, see
//! `Bench::run`). Numbers vary by machine and load; compare before and
//! after a change on the same machine, back to back.

use mtg_engine::cards::ids::*;
use mtg_engine::*;
use std::hint::black_box;
use std::time::{Duration, Instant};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

/// Forty assorted real cards, for libraries (so objects carry real card data).
const LIBRARY: [OracleId; 10] = [
    FOREST,
    MOUNTAIN,
    BEAR_CUB,
    GIANT_GROWTH,
    LLANOWAR_ELVES,
    SERRA_ANGEL,
    LIGHTNING_BOLT,
    OPT,
    ELVISH_ARCHDRUID,
    SAVANNAH_LIONS,
];

fn library() -> Vec<OracleId> {
    LIBRARY.iter().cycle().take(40).cloned().collect()
}

/// About 12 permanents, 4 cards in hand, 80 library cards: a typical
/// early-to-mid game position.
fn medium() -> GameState {
    Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[PLAINS, PLAINS, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, BEAR_CUB, OPT])
        .library(P0, &library())
        .library(P1, &library())
        .build()
}

/// About 40 permanents with lords, anthems, a characteristic-defining
/// creature, counters and a resolved pump: the layers have work to do.
fn big() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(
            P0,
            &[
                ELVISH_ARCHDRUID,
                ELVISH_ARCHDRUID,
                IMPERIOUS_PERFECT,
                WILT_LEAF_LIEGE,
                ANTHEM_OF_CHAMPIONS,
                LLANOWAR_ELVES,
                LLANOWAR_ELVES,
                TARMOGOYF,
                BEAR_CUB,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[SWAMP; 5])
        .battlefield(P1, &[PLAINS; 5])
        .battlefield(
            P1,
            &[
                DEATH_BARON,
                LYRA_DAWNBRINGER,
                SERRA_ANGEL,
                SERRA_ANGEL,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
            ],
        )
        .graveyard(P1, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, GIANT_GROWTH, BEAR_CUB])
        .library(P0, &library())
        .library(P1, &library())
        .build();
    // A resolved continuous effect (Giant Growth on a Bear Cub).
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast(&s, &GIANT_GROWTH, vec![Target::Object(bear)], &[forest]);
    resolve(&s)
}

/// The medium position with Jetmir, Nexus of Revels and eight creatures:
/// "as long as you control N or more creatures" statics, whose conditions
/// count creatures (each one's characteristics) inside the layers.
fn conditional() -> GameState {
    Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(
            P0,
            &[
                JETMIR_NEXUS_OF_REVELS,
                LLANOWAR_ELVES,
                BEAR_CUB,
                BEAR_CUB,
                SERRA_ANGEL,
                SAVANNAH_LIONS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[PLAINS, PLAINS, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH, BEAR_CUB, OPT])
        .library(P0, &library())
        .library(P1, &library())
        .build()
}

fn untapped(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_all_on_battlefield(player, card)
        .into_iter()
        .find(|id| !s.object(*id).unwrap().tapped)
        .expect("an untapped source")
}

fn cast(s: &GameState, card: &OracleId, targets: Vec<Target>, lands: &[ObjectId]) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::tap(lands))
            .build(),
    )
}

/// Passes priority until the top of the stack resolved.
fn resolve(s: &GameState) -> GameState {
    let depth = s.stack.len();
    let mut s = s.clone();
    while s.stack.len() >= depth {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Passes priority until `P0` is asked to declare attackers.
fn to_attackers(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !matches!(s.pending, Some(Decision::DeclareAttackers { .. })) {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn attack_with_all(s: &GameState) -> GameState {
    let attackers = s
        .creatures_controlled_by(P0)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            !o.tapped && !o.summoning_sick
        })
        .map(|attacker| AttackDeclaration {
            attacker,
            target: AttackTarget::Player(P1),
        })
        .collect();
    act(s, GameAction::declare_attackers(P0, attackers).build())
}

/// Answers every step (no blocks, default damage) until combat is over.
fn finish_combat(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.turn.step != Step::PostcombatMain && !s.is_finished() {
        let action = match s.pending.clone() {
            None => GameAction::pass(s.priority.unwrap()),
            Some(Decision::DeclareBlockers { player, .. }) => {
                GameAction::declare_blockers(player, vec![]).build()
            }
            Some(d) => panic!("unexpected decision {d:?}"),
        };
        s = act(&s, action);
    }
    s
}

/// Every permanent's characteristics, power and toughness in one layer
/// session: what a client's board view asks for.
fn board_view(s: &GameState) -> usize {
    s.with_layers(|| {
        s.battlefield
            .iter()
            .map(|id| {
                let c = s.characteristics_arc(*id).unwrap();
                c.abilities.len()
                    + s.power(*id).unwrap_or(0) as usize
                    + s.toughness(*id).unwrap_or(0) as usize
            })
            .sum()
    })
}

struct Bench {
    filter: Option<String>,
}

impl Bench {
    fn run<R>(&self, name: &str, mut f: impl FnMut() -> R) {
        if self
            .filter
            .as_ref()
            .is_some_and(|x| !name.contains(x.as_str()))
        {
            return;
        }
        // Warm up, then run for about 300 ms (or `BENCH_MS` milliseconds;
        // longer runs are handy under a profiler) in batches of about 10 ms,
        // and report the fastest batch's mean: the least disturbed by
        // whatever else the machine is doing.
        black_box(f());
        let ms = std::env::var("BENCH_MS").ok().and_then(|v| v.parse().ok());
        let budget = Duration::from_millis(ms.unwrap_or(300));
        let start = Instant::now();
        let mut best = Duration::MAX;
        while best == Duration::MAX || start.elapsed() < budget {
            let batch = Instant::now();
            let mut n = 0u32;
            while n < 3 || batch.elapsed() < Duration::from_millis(10) {
                black_box(f());
                n += 1;
            }
            best = best.min(batch.elapsed() / n);
        }
        let per = best;
        println!("{name:<44} {:>12.1} µs", per.as_secs_f64() * 1e6);
    }
}

fn main() {
    let bench = Bench {
        filter: std::env::args().nth(1),
    };
    for (label, s) in [
        ("medium", medium()),
        ("big", big()),
        ("conditional", conditional()),
    ] {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let bolt_spec = s
            .object(bolt)
            .unwrap()
            .card
            .cast_target_specs(None)
            .unwrap()[0]
            .clone();
        println!(
            "== {label}: {} objects, {} permanents",
            s.objects.len(),
            s.battlefield.len()
        );
        let n = |op: &str| format!("{label}/{op}");
        bench.run(&n("clone state"), || s.clone());
        bench.run(&n("serialize state (JSON)"), || {
            serde_json::to_string(&s).unwrap()
        });
        let json = serde_json::to_string(&s).unwrap();
        bench.run(&n("deserialize state (JSON)"), || {
            serde_json::from_str::<GameState>(&json).unwrap()
        });
        // "Warm" repeats a query on one state; "cold" alternates between two
        // states that differ, so a query can't reuse anything remembered
        // from an earlier one on an unchanged state (as the first query
        // after a change can't).
        let other = {
            let mut o = s.clone();
            o.consecutive_passes += 1;
            o
        };
        let mut flip = false;
        let mut cold = |f: &dyn Fn(&GameState) -> usize| {
            flip = !flip;
            f(if flip { &s } else { &other })
        };
        bench.run(&n("characteristics(bear), cold"), || {
            cold(&|s| s.characteristics_arc(bear).map_or(0, |c| c.abilities.len()))
        });
        bench.run(&n("characteristics(bear), warm"), || {
            s.characteristics_arc(bear)
        });
        bench.run(&n("power(bear), warm"), || s.power(bear));
        bench.run(&n("board view (all permanents), cold"), || {
            cold(&board_view)
        });
        bench.run(&n("board view (all permanents), warm"), || board_view(&s));
        bench.run(&n("legal targets (Lightning Bolt)"), || {
            s.legal_targets(&bolt_spec, P0, Some(bolt))
        });
        // The client queries a table asks on every refresh.
        bench.run(&n("query can_cast (Lightning Bolt)"), || {
            queries::can_cast(&s, bolt, false, None)
        });
        bench.run(&n("query can_cast (every card in hand)"), || {
            s.player(P0)
                .hand
                .iter()
                .filter(|c| queries::can_cast(&s, **c, false, None))
                .count()
        });
        bench.run(&n("query cast_info (Lightning Bolt)"), || {
            queries::cast_info(&s, bolt, false)
        });
        bench.run(&n("query abilities (every permanent)"), || {
            s.battlefield
                .iter()
                .map(|p| queries::abilities(&s, *p, None).len())
                .sum::<usize>()
        });
        bench.run(&n("query board_view"), || queries::board_view(&s));
        bench.run(&n("apply PassPriority"), || act(&s, GameAction::pass(P0)));
        let mountain = untapped(&s, P0, &MOUNTAIN);
        bench.run(&n("apply CastSpell (Lightning Bolt)"), || {
            cast(
                &s,
                &LIGHTNING_BOLT,
                vec![Target::Object(lions)],
                &[mountain],
            )
        });
        bench.run(&n("cast and resolve Lightning Bolt"), || {
            resolve(&cast(
                &s,
                &LIGHTNING_BOLT,
                vec![Target::Object(lions)],
                &[mountain],
            ))
        });
        let at_attackers = to_attackers(&s);
        bench.run(&n("apply DeclareAttackers (all)"), || {
            attack_with_all(&at_attackers)
        });
        let attacking = attack_with_all(&at_attackers);
        bench.run(&n("rest of combat (no blocks)"), || {
            finish_combat(&attacking)
        });
    }
}
