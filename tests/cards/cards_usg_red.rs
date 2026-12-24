//! Urza's Saga (USG): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} is not on the battlefield"))
}

/// `player` attacks with `attackers`, and it's time to declare blockers.
fn attacked_by(s: &GameState, player: PlayerId, attackers: &[ObjectId]) -> GameState {
    let s = to_declare_attackers(s);
    to_declare_blockers(&attack(
        &s,
        player,
        attackers,
        if player == P0 { P1 } else { P0 },
    ))
}

/// The active player is spared if their opponent was dealt damage this turn.
#[test]
fn antagonism_wants_damage_each_turn() {
    for (hurt, life) in [(P0, 15), (P1, 20)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P1, &[ANTAGONISM])
            .hand(P0, &[LIGHTNING_BOLT])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(hurt)],
            Payment::from_pool(),
        ));
        assert_eq!(through_end_step(&s).player(P0).life, life);
    }
}

/// Creatures that arrive after it can't block either; fliers can.
#[test]
fn falter_covers_later_creatures() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[FALTER])
        .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &FALTER, vec![], Payment::from_pool()));
    let s = attacked_by(&s, P0, &[bear]);
    let block_with = |c: &OracleId| try_declare_blocks(&s, P1, &[(on(&s, P1, c), bear)]).is_ok();
    assert!(!block_with(&HILL_GIANT) && block_with(&SERRA_ANGEL));
}

/// A blocked attacker's damage goes to the player it attacks.
#[test]
fn outmaneuver_lets_a_blocked_creature_hit_the_player() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OUTMANEUVER])
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let bear = on(&s, P1, &BEAR_CUB);
    let s = attacked_by(&s, P0, &[giant]);
    let s = block(&s, P1, bear, giant);
    let mountains: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != giant)
        .collect();
    let s = mountains.into_iter().fold(s, |s, m| {
        activate(&s, P0, m, 0, vec![], Payment::default()).unwrap()
    });
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &OUTMANEUVER,
        vec![Target::Object(giant)],
        1,
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

/// Only spells that are red, whatever they damage.
#[test]
fn sulfuric_vapors_adds_one_to_red_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SULFURIC_VAPORS])
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    let tim = on(&s, P0, &PRODIGAL_SORCERER);
    let s = resolve_top(
        &activate(&s, P0, tim, 0, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
}

/// The creature has haste and is sacrificed at the next end step.
#[test]
fn sneak_attack_lends_a_creature_for_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SNEAK_ATTACK])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let sneak = on(&s, P0, &SNEAK_ATTACK);
    let s = resolve_top(&activate(&s, P0, sneak, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![angel]);
    assert!(s.has_keyword(on(&s, P0, &SERRA_ANGEL), Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// The card found may be the one discarded; the library is shuffled last.
#[test]
fn gamble_finds_then_discards_at_random() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GAMBLE])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let bear = s.player(P0).library[0];
    let s = resolve_top(&cast(&s, P0, &GAMBLE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.player(P0).hand.is_empty());
}
