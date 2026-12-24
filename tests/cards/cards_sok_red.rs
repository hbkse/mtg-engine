//! Behaviour tests for the red Saviors of Kamigawa (SOK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const HOMURA: OracleId = HOMURA_HUMAN_ASCENDANT_HOMURAS_ESSENCE;

/// Homura dies and returns as the Essence, which pumps your creatures and
/// gives them flying and firebreathing.
#[test]
fn homura_returns_flipped() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMURA, GRIZZLY_BEARS])
        .hand(P0, &[WRATH_OF_GOD, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &HOMURA).unwrap();
    assert!(s.cant_block(id));
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &HOMURA).unwrap();
    assert_eq!(face_name(&s, id), "Homura's Essence");
    let c = s.characteristics(id).unwrap();
    assert_eq!((c.power, c.mana_value()), (None, 6));
    assert!(!c.is_creature());
    let s = {
        let mut s = s;
        s.players[0].mana_pool.add(ManaType::White, 1);
        s.players[0].mana_pool.add(ManaType::Red, 1);
        s
    };
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
    assert!(s.has_keyword(lions, Keyword::Flying));
    let i = ability_index(&s, lions, "gets +1/+0");
    let s = resolve_top(&activate(&s, P0, lions, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(lions), Some(5));
}

/// Undying Flames: damage equal to the nonland card's mana value; the copy
/// may have a new target; an empty library deals nothing (ruling).
#[test]
fn undying_flames_burns_again() {
    let s = Scenario::new()
        .hand(P0, &[UNDYING_FLAMES])
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[FOREST, HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &UNDYING_FLAMES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.player(P0).library.is_empty());
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Burning-Eye Zubera asks how much damage it was dealt, not what killed it.
#[test]
fn burning_eye_zubera_needs_four_damage() {
    for (spells, fires) in [
        (vec![LIGHTNING_BOLT, SHOCK], true),
        (vec![LIGHTNING_BOLT], false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BURNING_EYE_ZUBERA])
            .hand(P0, &[LIGHTNING_BOLT, SHOCK])
            .mana(P0, ManaType::Red, 2)
            .build();
        let zubera = Target::Object(on(&s, P0, &BURNING_EYE_ZUBERA));
        // The Shock resolves first, so that both hit it.
        let s = spells
            .iter()
            .fold(s, |s, card| go(&s, P0, card, vec![zubera]));
        let s = spells.iter().fold(s, |s, _| resolve_top(&s));
        assert!(s.find_on_battlefield(P0, &BURNING_EYE_ZUBERA).is_none());
        assert_eq!(s.pending.is_some() || !s.stack.is_empty(), fires);
        if fires {
            let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
            assert_eq!(s.player(P1).life, 17);
        }
    }
}
