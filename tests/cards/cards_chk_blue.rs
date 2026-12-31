//! Behaviour tests for the blue Champions of Kamigawa (CHK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Student of Elements: a state trigger as it gains flying, however it
/// does; Tobita, having none of its own, gives your creatures flying.
#[test]
fn student_of_elements_flips_once_it_has_flying() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[STUDENT_OF_ELEMENTS_TOBITA_MASTER_OF_WINDS, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[JUMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s
        .find_on_battlefield(P0, &STUDENT_OF_ELEMENTS_TOBITA_MASTER_OF_WINDS)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &JUMP,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Tobita, Master of Winds");
    assert_eq!(s.power(id), Some(3));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying) && s.has_keyword(id, Keyword::Flying));
    assert!(!s.has_keyword(giant, Keyword::Flying));
}

#[test]
fn consuming_vortex_returns_a_creature_to_its_owners_hand() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_VORTEX])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let s = cast(&s, P0, &CONSUMING_VORTEX, vec![bears], Payment::from_pool());
    assert_eq!(resolve_top(&s).player(P1).hand.len(), 1);
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Cut the Tethers: each Spirit's owner may pay {3} for it; only the ones not
/// paid for go back, all together.
#[test]
fn cut_the_tethers_asks_for_each_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[LANTERN_KAMI])
        .battlefield(P1, &[TEARDROP_KAMI, WANDERING_ONES, GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[CUT_THE_TETHERS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&go(&s, P0, &CUT_THE_TETHERS, vec![]));
    let lands = |s: &GameState| Payment {
        mana_sources: s
            .battlefield
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&ISLAND))
            .map(|id| ManaSource::new(id, 0, None))
            .collect(),
        ..Payment::default()
    };
    // P0 has no mana: nothing to ask, or a refusal.
    let mut s = s;
    let mut paid = false;
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::PayCost { .. },
        ..
    }) = s.pending.clone()
    {
        s = if player == P1 && !paid {
            paid = true;
            pay(&s, P1, Some(lands(&s)))
        } else {
            pay(&s, player, None)
        };
    }
    assert!(paid);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1, "the one not paid for");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Gifts Ungiven: with two or fewer cards found, the opponent must put them
/// all into the graveyard.
#[test]
fn gifts_ungiven_opponent_buries_two() {
    let s = Scenario::new()
        .hand(P0, &[GIFTS_UNGIVEN])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&go(&s, P0, &GIFTS_UNGIVEN, vec![Target::Player(P1)]));
    let lib = |c| find_in_library(&s, P0, c).unwrap();
    let four = vec![lib(&FOREST), lib(&ISLAND), lib(&SWAMP), lib(&PLAINS)];
    let forests: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let same = GameAction::ChooseObjects {
        player: P0,
        objects: forests,
    };
    assert!(apply(&s, same, &ApplyFlags::NONE).is_err(), "same name");
    let two = choose(&s, P0, four[..2].to_vec());
    assert!(two.pending.is_none());
    assert_eq!(
        (two.player(P0).hand.len(), two.player(P0).graveyard.len()),
        (0, 3)
    );
    let t = choose(&s, P0, four.clone());
    let t = choose(&t, P1, vec![four[0], four[3]]);
    assert_eq!(
        (t.player(P0).hand.len(), t.player(P0).graveyard.len()),
        (2, 3)
    );
    assert_eq!(t.player(P0).library.len(), 1);
}

/// Reweave: the controller looks for a permanent card sharing a type the
/// sacrificed permanent had.
#[test]
fn reweave_reveals_until_a_shared_type() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REWEAVE])
        .library(P1, &[HILL_GIANT, STORM_CROW, FOREST, SHOCK])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&go(&s, P0, &REWEAVE, vec![Target::Object(bears)]));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P1).library.len(), 3);
    let found = s.find_on_battlefield(P1, &STORM_CROW).is_some()
        || s.find_on_battlefield(P1, &HILL_GIANT).is_some();
    assert!(found && s.find_on_battlefield(P1, &FOREST).is_none());
}

/// Reweave: the sacrificed permanent's card types are those it had on the
/// battlefield (rule 608.2h), so an animated land finds a creature.
#[test]
fn reweave_looks_at_the_permanent_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRAS_GROUNDBREAKER, FOREST])
        .hand(P0, &[REWEAVE])
        .library(P0, &[SERRA_ANGEL, MOUNTAIN])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let forest = Target::Object(on(&s, P0, &FOREST));
    let breaker = on(&s, P0, &MISHRAS_GROUNDBREAKER);
    let s = activate(&s, P0, breaker, 0, vec![forest], Payment::default()).unwrap();
    let s = resolve_top(&go(&resolve_top(&s), P0, &REWEAVE, vec![forest]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

/// Sift Through Sands: two cards drawn, one discarded; The Unspeakable only
/// after both named spells.
#[test]
fn sift_through_sands_discards_one() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SIFT_THROUGH_SANDS, REACH_THROUGH_MISTS, PEER_THROUGH_DEPTHS],
        )
        .library(
            P0,
            &[
                FOREST,
                THE_UNSPEAKABLE,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&go(&s, P0, &REACH_THROUGH_MISTS, vec![]));
    let alone = resolve_top(&go(&s, P0, &SIFT_THROUGH_SANDS, vec![]));
    let hand = alone.player(P0).hand.clone();
    assert_eq!(hand.len(), 4);
    let alone = choose(&alone, P0, vec![hand[0]]);
    assert!(alone.pending.is_none(), "one of the two named spells");
    let s = resolve_top(&go(&s, P0, &PEER_THROUGH_DEPTHS, vec![]));
    let s = keep_order(&s);
    let s = resolve_top(&go(&s, P0, &SIFT_THROUGH_SANDS, vec![]));
    let s = choose(&s, P0, vec![s.player(P0).hand[0]]);
    let s = option(&s, P0, 1);
    let god = find_in_library(&s, P0, &THE_UNSPEAKABLE).unwrap();
    let s = choose(&s, P0, vec![god]);
    assert!(s.find_on_battlefield(P0, &THE_UNSPEAKABLE).is_some());
}

/// Answers "in any order" with the order offered.
fn keep_order(s: &GameState) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, player, cards),
        other => panic!("expected an order, got {other:?}"),
    }
}

/// Hisoka, Minamo Sensei counters a spell only if the card discarded for the
/// ability has its mana value.
#[test]
fn hisoka_counters_a_spell_of_the_discarded_cards_mana_value() {
    for (discarded, countered) in [(LIGHTNING_BOLT, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[HISOKA_MINAMO_SENSEI])
            .hand(P1, std::slice::from_ref(&discarded))
            .hand(P0, &[GIANT_GROWTH])
            .battlefield(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 1)
            .mana(P1, ManaType::Blue, 3)
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = go(&s, P0, &GIANT_GROWTH, vec![Target::Object(giant)]);
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let hisoka = s.find_on_battlefield(P1, &HISOKA_MINAMO_SENSEI).unwrap();
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(s.player(P1).hand[0])],
            ..Payment::from_pool()
        };
        let s = activate(&s, P1, hisoka, 0, vec![Target::Object(spell)], pay).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.stack.is_empty(), countered);
    }
}
