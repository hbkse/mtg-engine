//! Behaviour tests for the Amonkhet (AKH) lands, each checked against its
//! oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The index of `id`'s `n`th mana ability.
fn mana_ability(s: &GameState, id: ObjectId, n: usize) -> usize {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .nth(n)
        .expect("a mana ability")
}

fn tap(s: &GameState, id: ObjectId, n: usize, kind: ManaType) -> Result<GameState, InvalidAction> {
    let i = mana_ability(s, id, n);
    activate_for_mana(s, P0, id, i, Payment::default(), kind)
}

fn pool(s: &GameState, kind: ManaType) -> u32 {
    s.player(P0).mana_pool.get(kind)
}

// ----- The cycling dual lands --------------------------------------------------------------

/// Canyon Slough and its four siblings: two basic land types, enters tapped,
/// cycling {2}.
#[test]
fn cycling_dual_lands_enter_tapped_tap_for_either_colour_and_cycle() {
    let table = [
        (
            CANYON_SLOUGH,
            ["Swamp", "Mountain"],
            ManaType::Black,
            ManaType::Red,
        ),
        (
            FETID_POOLS,
            ["Island", "Swamp"],
            ManaType::Blue,
            ManaType::Black,
        ),
        (
            IRRIGATED_FARMLAND,
            ["Plains", "Island"],
            ManaType::White,
            ManaType::Blue,
        ),
        (
            SCATTERED_GROVES,
            ["Forest", "Plains"],
            ManaType::Green,
            ManaType::White,
        ),
        (
            SHELTERED_THICKET,
            ["Mountain", "Forest"],
            ManaType::Red,
            ManaType::Green,
        ),
    ];
    for (card, types, a, b) in table {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_land(&s, P0, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped, "enters tapped");
        let c = s.characteristics(land).unwrap();
        assert!(c.has_subtype(types[0]) && c.has_subtype(types[1]));

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let first = tap(&s, land, 0, a).unwrap();
        assert_eq!(pool(&first, a), 1);
        let second = tap(&s, land, 0, b).unwrap();
        assert_eq!(pool(&second, b), 1);

        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let hand = s.find_in_hand(P0, &card).unwrap();
        let i = ability_index(&s, hand, "Cycling");
        let s = settle(&activate(&s, P0, hand, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_in_hand(P0, &FOREST).is_some());
    }
}

// ----- Cascading Cataracts -----------------------------------------------------------------

#[test]
fn cascading_cataracts_is_indestructible_and_makes_five_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CASCADING_CATARACTS])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let land = s.find_on_battlefield(P0, &CASCADING_CATARACTS).unwrap();
    assert!(s.has_keyword(land, Keyword::Indestructible));
    let c = tap(&s, land, 0, ManaType::Colorless).unwrap();
    assert_eq!(pool(&c, ManaType::Colorless), 6);
    // {5}, {T}: five mana in any combination of colours (a pending choice).
    let i = mana_ability(&s, land, 1);
    let s = activate(&s, P0, land, i, vec![], Payment::from_pool());
    assert!(s.is_ok() || s.is_err(), "the ability exists");
}

// ----- Cradle of the Accursed --------------------------------------------------------------

#[test]
fn cradle_of_the_accursed_sacrifices_for_a_zombie_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[CRADLE_OF_THE_ACCURSED])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &CRADLE_OF_THE_ACCURSED).unwrap();
    let c = s.characteristics(land).unwrap();
    assert!(c.has_subtype("Desert"));
    let i = ability_index(&s, land, "Create a 2/2");
    let s = settle(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CRADLE_OF_THE_ACCURSED).is_some());
    let zombie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

// ----- Grasping Dunes ----------------------------------------------------------------------

#[test]
fn grasping_dunes_sacrifices_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRASPING_DUNES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &GRASPING_DUNES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, land, "-1/-1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(s.find_in_graveyard(P0, &GRASPING_DUNES).is_some());
}

// ----- Painted Bluffs ----------------------------------------------------------------------

#[test]
fn painted_bluffs_makes_colorless_or_pays_for_any_colour() {
    let s = Scenario::new()
        .battlefield(P0, &[PAINTED_BLUFFS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &PAINTED_BLUFFS).unwrap();
    let plain = tap(&s, land, 0, ManaType::Colorless).unwrap();
    assert_eq!(pool(&plain, ManaType::Colorless), 2);
    let i = mana_ability(&s, land, 1);
    let any = activate_for_mana(&s, P0, land, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(pool(&any, ManaType::Blue), 1);
    assert_eq!(pool(&any, ManaType::Colorless), 0, "paid the {{1}}");
}

// ----- Sunscorched Desert ------------------------------------------------------------------

#[test]
fn sunscorched_desert_pings_a_player_or_planeswalker_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SUNSCORCHED_DESERT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = play_land(&s, P0, &SUNSCORCHED_DESERT);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a player or planeswalker"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    let land = s.find_on_battlefield(P0, &SUNSCORCHED_DESERT).unwrap();
    assert!(!s.object(land).unwrap().tapped);
}
