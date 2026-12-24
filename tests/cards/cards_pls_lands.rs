//! Behaviour tests for the Planeshift (PLS) lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn cards_14_lair(lair: OracleId, types: [ManaType; 3]) {
    let board = || {
        Scenario::new()
            .hand(P0, std::slice::from_ref(&lair))
            .battlefield_tapped(P0, &[FOREST])
            .battlefield(P0, &[RITHS_GROVE, ISLAND])
    };
    let s = board().build();
    let s = resolve_stack(&play_land(&s, P0, &lair));
    // Either return the (tapped) Forest or sacrifice; a Lair can't pay.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let other = s
        .find_on_battlefield(P0, &RITHS_GROVE)
        .filter(|_| lair != RITHS_GROVE);
    if let Some(grove) = other {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![grove]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    // An untapped land can be returned too.
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        choose(&s, P0, vec![island])
            .find_in_hand(P0, &ISLAND)
            .is_some()
    );
    let returned = choose(&s, P0, vec![forest]);
    assert!(returned.find_in_hand(P0, &FOREST).is_some());
    let land = returned.find_on_battlefield(P0, &lair).unwrap();
    let sacrificed = choose(&s, P0, vec![]);
    assert!(sacrificed.find_in_graveyard(P0, &lair).is_some());
    assert!(sacrificed.find_on_battlefield(P0, &FOREST).is_some());

    // Each colour it makes.
    let i = 1;
    for mana in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        let r = activate_for_mana(&returned, P0, land, i, Payment::default(), mana);
        assert_eq!(r.is_ok(), types.contains(&mana), "{mana:?}");
    }

    // With nothing else to return it's sacrificed, but can be tapped first.
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&lair))
        .build();
    let s = play_land(&s, P0, &lair);
    let land = s.find_on_battlefield(P0, &lair).unwrap();
    let s = activate_for_mana(&s, P0, land, 1, Payment::default(), types[0]).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &lair).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn crosiss_catacombs() {
    cards_14_lair(
        CROSISS_CATACOMBS,
        [ManaType::Blue, ManaType::Black, ManaType::Red],
    );
}

#[test]
fn darigaazs_caldera() {
    cards_14_lair(
        DARIGAAZS_CALDERA,
        [ManaType::Black, ManaType::Red, ManaType::Green],
    );
}

#[test]
fn dromars_cavern() {
    cards_14_lair(
        DROMARS_CAVERN,
        [ManaType::White, ManaType::Blue, ManaType::Black],
    );
}

#[test]
fn riths_grove() {
    cards_14_lair(
        RITHS_GROVE,
        [ManaType::Red, ManaType::Green, ManaType::White],
    );
}

fn cards_14_city_upkeep(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[FORSAKEN_CITY])
        .hand(P0, hand)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty())
}

#[test]
fn forsaken_city_untaps_only_by_exiling_a_card() {
    let s = cards_14_city_upkeep(&[SHOCK]);
    let city = s.find_on_battlefield(P0, &FORSAKEN_CITY).unwrap();
    // It didn't untap during the untap step.
    assert!(s.object(city).unwrap().tapped);
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let paid = choose(&s, P0, vec![shock]);
    assert!(!paid.object(city).unwrap().tapped);
    assert_eq!(exiled_owned_by(&paid, P0).len(), 1);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(city).unwrap().tapped);
    assert!(declined.find_in_hand(P0, &SHOCK).is_some());
    // Any colour.
    for mana in [ManaType::White, ManaType::Green] {
        assert!(activate_for_mana(&paid, P0, city, 2, Payment::default(), mana).is_ok());
    }
}

#[test]
fn forsaken_city_may_exile_when_untapped_and_does_nothing_with_no_cards() {
    let s = cards_14_city_upkeep(&[]);
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FORSAKEN_CITY])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

fn cards_14_crater(
    s: &GameState,
    crater: ObjectId,
    mana: ManaType,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: crater,
            ability: 0,
            mana: vec![mana],
        }],
        ..Payment::default()
    };
    activate(s, P0, crater, 0, vec![], payment)
}

#[test]
fn meteor_crater_makes_a_colour_of_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[METEOR_CRATER, SAVANNAH_LIONS, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let crater = s.find_on_battlefield(P0, &METEOR_CRATER).unwrap();
    let tap = |mana| cards_14_crater(&s, crater, mana);
    let done = tap(ManaType::White).unwrap();
    assert_eq!(done.player(P0).mana_pool.total(), 1);
    assert!(tap(ManaType::Green).is_err());
    assert!(tap(ManaType::Colorless).is_err());

    // Only colorless permanents: no colour to choose.
    let s = Scenario::new()
        .battlefield(P0, &[METEOR_CRATER, SOL_RING])
        .build();
    let crater = s.find_on_battlefield(P0, &METEOR_CRATER).unwrap();
    for mana in [ManaType::White, ManaType::Colorless] {
        let r = cards_14_crater(&s, crater, mana);
        assert!(r.map_or(true, |d| d.player(P0).mana_pool.total() == 0));
    }
}

fn cards_15_land_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_15_mana_ability(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

#[test]
fn terminal_moraine_taps_for_colorless_or_fetches_a_basic_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[TERMINAL_MORAINE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let moraine = cards_15_land_on(&s, P0, &TERMINAL_MORAINE);
    let i = cards_15_mana_ability(&s, moraine);
    let tapped = activate(&s, P0, moraine, i, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 3);

    let i = ability_index(&s, moraine, "Search");
    let s = resolve_top(&activate(&s, P0, moraine, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &TERMINAL_MORAINE).is_none());
    // The search may fail to find.
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = cards_15_land_on(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}

fn cards_15_ruins(mine: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TREVAS_RUINS])
        .battlefield(P0, mine)
        .build();
    play_land(&s, P0, &TREVAS_RUINS)
}

#[test]
fn trevas_ruins_is_kept_by_returning_a_non_lair_land() {
    let s = resolve_top(&cards_15_ruins(&[FOREST]));
    let forest = cards_15_land_on(&s, P0, &FOREST);
    let kept = choose(&s, P0, vec![forest]);
    assert!(kept.find_on_battlefield(P0, &TREVAS_RUINS).is_some());
    assert!(kept.find_in_hand(P0, &FOREST).is_some());

    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &TREVAS_RUINS).is_none());
    assert!(declined.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn trevas_ruins_cant_return_a_lair_and_can_tap_before_being_sacrificed() {
    // Neither itself nor another Lair will do.
    let s = cards_15_ruins(&[TREVAS_RUINS]);
    let new = s.battlefield.iter().copied().max_by_key(|id| id.0).unwrap();
    let i = cards_15_mana_ability(&s, new);
    // Tapped for mana while the trigger waits.
    let s = activate_for_mana(&s, P0, new, i, Payment::default(), ManaType::Blue).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(
        s.battlefield.len(),
        1,
        "the old Ruins stays, the new one is gone"
    );
}
