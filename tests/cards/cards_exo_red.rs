//! Behaviour tests for the red Exodus (EXO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Keeper of the Flame: an opponent with more life, asked only as it is activated (ruling).
#[test]
fn keeper_of_the_flame_asks_its_condition_as_it_is_activated() {
    let start = |life| {
        Scenario::new()
            .battlefield(P0, &[KEEPER_OF_THE_FLAME])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .life(P1, life)
            .build()
    };
    let use_it = |s: &GameState| {
        let keeper = s.find_on_battlefield(P0, &KEEPER_OF_THE_FLAME).unwrap();
        activate(
            s,
            P0,
            keeper,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(use_it(&start(20)).is_err());
    let s = use_it(&start(21)).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}

/// Mogg Assassin: you choose an opponent's creature, then they choose any;
/// the flip decides which is destroyed.
#[test]
fn mogg_assassin_flips_between_two_targets() {
    let mut fates = [0, 0];
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[MOGG_ASSASSIN])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .build();
        let assassin = s.battlefield[0];
        let giant = s.battlefield[1];
        let own = vec![Target::Object(assassin)];
        assert!(activate(&s, P0, assassin, 0, own, Payment::default()).is_err());
        let on = vec![Target::Object(giant)];
        let s = activate(&s, P0, assassin, 0, on, Payment::default()).unwrap();
        let s = resolve_top(&opponent_targets(&s, P1, assassin));
        match (s.object(giant), s.object(assassin)) {
            (None, Some(_)) => fates[0] += 1,
            (Some(_), None) => fates[1] += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!(fates[0] > 0 && fates[1] > 0, "{fates:?}");
}

/// Paroxysm: a land on top destroys the creature, anything else pumps it,
/// in its controller's upkeep.
#[test]
fn paroxysm_reveals_the_controllers_top_card() {
    for (top, power) in [(FOREST, None), (SHOCK, Some(6))] {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P1, &[HILL_GIANT])
            .attached(P0, &PAROXYSM, P1, &HILL_GIANT)
            .library(P1, &[top, ISLAND])
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&to_upkeep_trigger(&s));
        assert_eq!(s.power(giant), power);
        assert_eq!(s.player(P1).library.len(), 2);
    }
}

/// Fighting Chance: each blocker whose flip is won deals no combat damage,
/// the others do.
#[test]
fn fighting_chance_flips_for_each_blocker() {
    let mut damage = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CRAW_WURM, MOUNTAIN])
            .counters(P0, &CRAW_WURM, CounterKind::PlusOnePlusOne, 2)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[FIGHTING_CHANCE])
            .build();
        let a = s.battlefield[0];
        let mountain = s.battlefield[1];
        let blockers = [s.battlefield[2], s.battlefield[3]];
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        let s = try_declare_blocks(&s, P1, &blockers.map(|b| (b, a))).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FIGHTING_CHANCE,
            vec![],
            Payment::tap(&[mountain]),
        ));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        damage.insert(s.object(a).unwrap().damage);
    }
    assert!(damage.is_subset(&[0, 2, 3, 5].into()), "{damage:?}");
    assert!(damage.len() > 2, "{damage:?}");
}

/// Cinder Crawler pumps only while blocked.
#[test]
fn cinder_crawler_pumps_only_while_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CINDER_CRAWLER, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (it, mountain, giant) = (s.battlefield[0], s.battlefield[1], s.battlefield[2]);
    let pump = |s: &GameState| activate(s, P0, it, 0, vec![], Payment::tap(&[mountain]));
    let s = attack(&s, P0, &[it], P1);
    assert!(pump(&s).is_err());
    let s = block(&to_declare_blockers(&s), P1, giant, it);
    assert_eq!(resolve_top(&pump(&s).unwrap()).power(it), Some(2));
}

/// Monstrous Hound attacks with more lands than the opponent, and blocks
/// with more than the attacker.
#[test]
fn monstrous_hound_needs_more_lands() {
    for (yours, can) in [(2, false), (3, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MONSTROUS_HOUND])
            .battlefield(P0, &vec![MOUNTAIN; yours])
            .battlefield(P1, &[FOREST, FOREST])
            .build();
        let hound = s.battlefield[0];
        assert_eq!(try_declare_attack(&s, P0, &[hound], P1).is_ok(), can);
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT, FOREST, FOREST])
            .battlefield(P1, &[MONSTROUS_HOUND])
            .battlefield(P1, &vec![MOUNTAIN; yours])
            .build();
        let giant = s.battlefield[0];
        let hound = s.find_on_battlefield(P1, &MONSTROUS_HOUND).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
        assert_eq!(try_declare_blocks(&s, P1, &[(hound, giant)]).is_ok(), can);
    }
}

/// Price of Progress: twice each player's own nonbasic lands.
#[test]
fn price_of_progress_counts_nonbasic_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PRICE_OF_PROGRESS])
        .battlefield(P0, &[WASTELAND, MOUNTAIN])
        .battlefield(P1, &[WASTELAND, ANCIENT_TOMB, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRICE_OF_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 16));
}

/// "As an additional cost to cast this spell, discard a card at random."
#[test]
fn sonic_burst_costs_a_card_at_random() {
    let with = |rest: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .hand(P0, &[SONIC_BURST])
            .hand(P0, rest)
            .build()
    };
    let target = || vec![Target::Player(P1)];
    assert!(try_cast(&with(&[]), P0, &SONIC_BURST, target(), Payment::from_pool()).is_err());
    let s = with(&[FOREST, FOREST]);
    let s = cast(&s, P0, &SONIC_BURST, target(), Payment::from_pool());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}
