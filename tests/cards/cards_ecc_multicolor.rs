//! Behaviour tests for the multicolor Lorwyn Eclipsed Commander (ECC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn blast(s: &GameState, player: PlayerId, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        player,
        &PUNCTURE_BLAST,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Auntie Ool: "Whenever one or more -1/-1 counters are put on a creature,
/// draw a card if you control that creature. If you don't control it, its
/// controller loses 1 life."
#[test]
fn auntie_ool_draws_for_yours_and_drains_for_theirs() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PUNCTURE_BLAST])
        .battlefield(P0, &[AUNTIE_OOL_CURSEWRETCH, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let yours = blast(&s, P0, bf(&s, P0, &SERRA_ANGEL));
    assert_eq!(yours.stack.len(), 1, "once for three counters");
    let yours = resolve_top(&yours);
    assert_eq!(yours.player(P0).hand.len(), 1);
    assert_eq!((yours.player(P0).life, yours.player(P1).life), (20, 20));
    // The Giant dies of it: its last controller still loses the life.
    let theirs = resolve_top(&blast(&s, P0, bf(&s, P1, &HILL_GIANT)));
    assert!(theirs.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(theirs.player(P0).hand.len(), 0);
    assert_eq!((theirs.player(P0).life, theirs.player(P1).life), (20, 19));
}

/// Auntie Ool: counters two sources put on one creature at the same time
/// (two creatures with wither, 120.3d) are one event.
#[test]
fn auntie_ool_triggers_once_for_simultaneous_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AUNTIE_OOL_CURSEWRETCH, CRAW_WURM])
        .battlefield(P1, &[BOGGART_RAM_GANG, VILLAGE_PILLAGERS])
        .unknown_library(P0, 3)
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = to_declare_blockers(&attack(&s, P0, &[wurm], P1));
    let blocks = vec![
        (bf(&s, P1, &BOGGART_RAM_GANG), wurm),
        (bf(&s, P1, &VILLAGE_PILLAGERS), wurm),
    ];
    let mut g = Game { s };
    g.block(P1, &blocks);
    let s = advance_until(&g.s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = if s.stack.is_empty() {
        let d = s.pending.clone().unwrap();
        act(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: default_damage_assignment(&d),
            },
        )
    } else {
        s
    };
    let auntie = bf(&s, P0, &AUNTIE_OOL_CURSEWRETCH);
    let hers = s
        .stack
        .iter()
        .filter(|e| !e.is_spell() && e.source_object() == auntie)
        .count();
    assert_eq!(hers, 1);
}

/// Auntie Ool: "Ward—Blight 2."
#[test]
fn auntie_ools_ward_is_paid_by_blighting() {
    let position = |creatures: &[OracleId]| {
        let s = plenty(Scenario::new().active_player(P1), P1)
            .hand(P1, &[MURDER])
            .battlefield(P0, &[AUNTIE_OOL_CURSEWRETCH])
            .battlefield(P1, creatures)
            .unknown_library(P0, 3)
            .build();
        let auntie = bf(&s, P0, &AUNTIE_OOL_CURSEWRETCH);
        // The ward trigger resolves.
        resolve_top(&cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(auntie)],
            Payment::from_pool(),
        ))
    };
    // With no creature it can't be paid (701.68b).
    let s = position(&[]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &AUNTIE_OOL_CURSEWRETCH).is_some());

    let asked = position(&[GRIZZLY_BEARS, SERRA_ANGEL]);
    // Declined, the spell is countered.
    let s = choose(&asked, P1, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &AUNTIE_OOL_CURSEWRETCH).is_some());
    // Paid, both counters go on one creature, even one that dies of it;
    // Auntie Ool sees them.
    let bears = bf(&asked, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose(&asked, P1, vec![bears]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &AUNTIE_OOL_CURSEWRETCH).is_some());
}

/// Dread Tiller: "When this creature enters, put a -1/-1 counter on target
/// creature"; "Whenever a creature with a -1/-1 counter on it dies, you may
/// put a land card from your hand or graveyard onto the battlefield
/// tapped."
#[test]
fn dread_tiller_grows_your_lands_as_blighted_creatures_die() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DREAD_TILLER, MURDER, FOREST])
        .graveyard(P0, &[ISLAND, HILL_GIANT])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &DREAD_TILLER, vec![], Payment::from_pool()));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let dead = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    let asked = resolve_top(&dead);
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let island = asked.find_in_graveyard(P0, &ISLAND).unwrap();
    for (land, card) in [(forest, &FOREST), (island, &ISLAND)] {
        let s = choose(&asked, P0, vec![land]);
        assert!(s.object(bf(&s, P0, card)).unwrap().tapped);
    }
    let none = choose(&asked, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    // A creature with no counter doesn't trigger it; Dread Tiller itself,
    // with one, does.
    let bears = bf(&none, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &none,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER, FOREST])
        .battlefield(P0, &[DREAD_TILLER])
        .counters(P0, &DREAD_TILLER, CounterKind::MinusOneMinusOne, 1)
        .build();
    let tiller = bf(&s, P0, &DREAD_TILLER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(tiller)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
}

/// The Reaper, King No More: "When The Reaper enters, put a -1/-1 counter
/// on each of up to two target creatures"; "Whenever a creature an opponent
/// controls with a -1/-1 counter on it dies, you may put that card onto the
/// battlefield under your control. Do this only once each turn."
#[test]
fn the_reaper_takes_one_blighted_creature_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_REAPER_KING_NO_MORE])
        .battlefield(P1, &[LLANOWAR_ELVES, TUNDRA_WOLVES, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_REAPER_KING_NO_MORE,
        vec![],
        Payment::from_pool(),
    ));
    // Up to two: none is fine.
    let none = choose_targets(&s, P0, vec![]);
    assert!(none.pending.is_none());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let one = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(minus(&one, angel), 1);

    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let wolves = bf(&s, P1, &TUNDRA_WOLVES);
    let both = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(elves), Target::Object(wolves)],
    ));
    assert_eq!(both.stack.len(), 2, "both died and triggered");
    let first = resolve_top(&both);
    let taken = |s: &GameState| {
        [LLANOWAR_ELVES, TUNDRA_WOLVES]
            .iter()
            .filter(|c| s.find_on_battlefield(P0, c).is_some())
            .count()
    };
    let yes = resolve_stack(&option(&first, P0, 1));
    assert_eq!(taken(&yes), 1);
    assert!(yes.pending.is_none(), "only once each turn");
    // Declining the first leaves the second.
    let second = resolve_stack(&option(&first, P0, 0));
    assert_eq!(taken(&option(&second, P0, 1)), 1);
}

/// The Reaper, King No More: a creature with no -1/-1 counter, or one of
/// yours, stays dead.
#[test]
fn the_reaper_wants_blighted_creatures_of_your_opponents() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[THE_REAPER_KING_NO_MORE, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Mass of Mysteries: another Elemental you control has myriad this turn;
/// against one opponent it triggers and makes nothing.
#[test]
fn mass_of_mysteries_gives_another_elemental_myriad() {
    let s = Scenario::new()
        .battlefield(P0, &[MASS_OF_MYSTERIES, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P1, &[FIRE_ELEMENTAL])
        .unknown_library(P1, 3)
        .build();
    let mass = bf(&s, P0, &MASS_OF_MYSTERIES);
    let air = bf(&s, P0, &AIR_ELEMENTAL);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    for wrong in [
        mass,
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &FIRE_ELEMENTAL),
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(air)]));
    ability_index(&s, air, "Myriad");
    let there = s.battlefield.len();
    let s = attack(&to_declare_attackers(&s), P0, &[mass, air], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), there, "P1 is the only opponent");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.abilities_of(air).len(), 1, "only flying");
}
