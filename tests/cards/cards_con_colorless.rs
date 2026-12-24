//! Behaviour tests for the colorless Conflux (CON) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Armillary Sphere: {2}, {T}, sacrifice: up to two basic land cards to hand.
#[test]
fn armillary_sphere_fetches_up_to_two_basic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMILLARY_SPHERE])
        .library(P0, &[COMMAND_TOWER, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sphere = bf(&s, P0, &ARMILLARY_SPHERE);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let tower = find_in_library(&s, P0, &COMMAND_TOWER).unwrap();
    let i = ability_index(&s, sphere, "basic land");
    let s = resolve_top(&activate(&s, P0, sphere, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert!(!candidates.contains(&tower), "basic lands only");
    let s = choose(&s, P0, vec![forest, island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &ARMILLARY_SPHERE).is_some());
}

/// Font of Mythos: each player draws two additional cards in their own draw step.
#[test]
fn font_of_mythos_draws_two_extra_for_each_player() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[FONT_OF_MYTHOS])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.turn.active_player == P0
    });
    // The first player skips the draw of turn one; the Font still draws two.
    assert_eq!(s.player(P0).hand.len(), 2);
    // The opponent's draw step: one draw and two more.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.turn.active_player == P1
    });
    assert_eq!(s.player(P1).hand.len(), 3, "the opponent too");
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Kaleidostone: draws when it enters; {5}, {T}, sacrifice: {W}{U}{B}{R}{G}.
#[test]
fn kaleidostone_draws_and_makes_five_colors() {
    let s = Scenario::new()
        .hand(P0, &[KALEIDOSTONE])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &KALEIDOSTONE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[KALEIDOSTONE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let stone = bf(&s, P0, &KALEIDOSTONE);
    let i = s
        .abilities_of(stone)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap();
    for colour in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(colour), 1);
    }
    assert!(s.find_in_graveyard(P0, &KALEIDOSTONE).is_some());
}

/// Mana Cylix: {1}, {T}: one mana of any color.
#[test]
fn mana_cylix_makes_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_CYLIX])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cylix = bf(&s, P0, &MANA_CYLIX);
    for colour in [ManaType::Red, ManaType::Blue] {
        let t = activate_for_mana(&s, P0, cylix, 0, Payment::from_pool(), colour).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(colour), 1);
    }
}

/// Manaforce Mace: +1/+1 for each basic land type among your lands.
#[test]
fn manaforce_mace_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, MOUNTAIN])
        .attached(P0, &MANAFORCE_MACE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Obelisk of Alara: five {T} abilities, one for each color.
#[test]
fn obelisk_of_alara_has_five_abilities() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[OBELISK_OF_ALARA, GRIZZLY_BEARS])
            .library(P0, &[FOREST; 4])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let go = |fragment: &str, targets: Vec<Target>, pay: Payment| {
        let s = setup();
        let obelisk = bf(&s, P0, &OBELISK_OF_ALARA);
        let i = ability_index(&s, obelisk, fragment);
        resolve_top(&activate(&s, P0, obelisk, i, targets, pay).unwrap())
    };
    let s = go("gain 5 life", vec![], Payment::from_pool());
    assert_eq!(s.player(P0).life, 25);
    let s = go("Draw a card", vec![], Payment::from_pool());
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Discard { .. },
            ..
        }) => {
            let hand = s.player(player).hand.clone();
            choose(&s, player, hand[..1].to_vec())
        }
        other => panic!("expected the discard, got {other:?}"),
    };
    assert_eq!(s.player(P0).hand.len(), 1, "drew one and discarded one");
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let setup_bears = setup();
    let bears = bf(&setup_bears, P0, &GRIZZLY_BEARS);
    let s = go("-2/-2", vec![Target::Object(bears)], Payment::from_pool());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = go("3 damage", vec![Target::Player(P1)], Payment::from_pool());
    assert_eq!(s.player(P1).life, 17);
    let s = go("+4/+4", vec![Target::Object(bears)], Payment::from_pool());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
}
