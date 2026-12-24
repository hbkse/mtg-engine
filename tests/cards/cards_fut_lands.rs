//! Behaviour tests for the Future Sight (FUT) lands: each test plays,
//! activates or triggers the card and checks the result against its oracle
//! text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dakmor Salvage: "This land enters tapped. {T}: Add {B}."
#[test]
fn dakmor_salvage_enters_tapped() {
    let s = Scenario::new().hand(P0, &[DAKMOR_SALVAGE]).build();
    let s = play_land(&s, P0, &DAKMOR_SALVAGE);
    let land = s.find_on_battlefield(P0, &DAKMOR_SALVAGE).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

/// Dakmor Salvage: "Dredge 2". Ruling: each draw is performed one at a
/// time; a dredge card milled by the first dredge may replace the second.
#[test]
fn dakmor_salvage_dredges_each_draw() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .graveyard(P0, &[DAKMOR_SALVAGE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    // The first draw: dredge.
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &DAKMOR_SALVAGE).is_some());
    // The second draw: it's in hand now, so nothing to dredge: drawn.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Llanowar Reborn: "This land enters tapped. {T}: Add {G}. Graft 1".
/// Ruling: the counter doesn't affect the land itself; a creature entering
/// may take it.
#[test]
fn llanowar_reborn_grafts_onto_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_REBORN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play_land(&s, P0, &LLANOWAR_REBORN);
    let land = s.find_on_battlefield(P0, &LLANOWAR_REBORN).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(
        s.object(land)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&1)
    );
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
}

/// The indices of `id`'s mana abilities, in order.
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Keldon Megaliths: enters tapped; {T}: Add {R}; hellbent — {1}{R}, {T}:
/// 1 damage to any target, only with no cards in hand.
#[test]
fn keldon_megaliths_pings_only_when_hellbent() {
    let s = Scenario::new().hand(P0, &[KELDON_MEGALITHS]).build();
    let s = play_land(&s, P0, &KELDON_MEGALITHS);
    let land = s.find_on_battlefield(P0, &KELDON_MEGALITHS).unwrap();
    assert!(s.object(land).unwrap().tapped);
    for cards_in_hand in [1usize, 0] {
        let mut sc =
            Scenario::new()
                .battlefield(P0, &[KELDON_MEGALITHS])
                .mana(P0, ManaType::Red, 2);
        if cards_in_hand > 0 {
            sc = sc.hand(P0, &[GRIZZLY_BEARS]);
        }
        let s = sc.build();
        let land = s.find_on_battlefield(P0, &KELDON_MEGALITHS).unwrap();
        let i = ability_index(&s, land, "Hellbent");
        let r = activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(r.is_ok(), cards_in_hand == 0, "{cards_in_hand} in hand");
        if let Ok(s) = r {
            let s = resolve_top(&s);
            assert_eq!(s.player(P1).life, 19);
        }
    }
    // The hand size doesn't matter once it is on the stack.
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_MEGALITHS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let land = s.find_on_battlefield(P0, &KELDON_MEGALITHS).unwrap();
    let i = ability_index(&s, land, "Hellbent");
    let s = activate(
        &s,
        P0,
        land,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = Scenario::new().hand(P0, &[GRIZZLY_BEARS]).add_to(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// New Benalia: enters tapped, scry 1; {T}: Add {W}.
#[test]
fn new_benalia_scries_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[NEW_BENALIA])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = play_land(&s, P0, &NEW_BENALIA);
    let land = s.find_on_battlefield(P0, &NEW_BENALIA).unwrap();
    assert!(s.object(land).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

/// Tolaria West: enters tapped; transmute {1}{U}{U} finds a card with mana
/// value 0 (a land, or an {X} card such as Walking Ballista), only as a
/// sorcery and only from hand.
#[test]
fn tolaria_west_transmutes_for_mana_value_zero() {
    let s = Scenario::new()
        .hand(P0, &[TOLARIA_WEST])
        .library(P0, &[GRIZZLY_BEARS, WALKING_BALLISTA, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &TOLARIA_WEST).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let ballista = find_in_library(&s, P0, &WALKING_BALLISTA).unwrap();
    let s = choose(&s, P0, vec![ballista]);
    assert!(s.find_in_hand(P0, &WALKING_BALLISTA).is_some());
    assert!(s.find_in_graveyard(P0, &TOLARIA_WEST).is_some());
    // Not at instant speed.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TOLARIA_WEST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &TOLARIA_WEST).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());
}

/// Grove of the Burnwillows: {C}, or {R}/{G} and each opponent gains 1.
#[test]
fn grove_of_the_burnwillows_gives_the_opponent_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GROVE_OF_THE_BURNWILLOWS])
        .build();
    let grove = s
        .find_on_battlefield(P0, &GROVE_OF_THE_BURNWILLOWS)
        .unwrap();
    let ab = mana_abilities(&s, grove);
    let c = activate_for_mana(
        &s,
        P0,
        grove,
        ab[0],
        Payment::default(),
        ManaType::Colorless,
    )
    .unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(c.player(P1).life, 20);
    for color in [ManaType::Red, ManaType::Green] {
        let t = activate_for_mana(&s, P0, grove, ab[1], Payment::default(), color).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(color), 1);
        assert_eq!(t.player(P1).life, 21);
        assert_eq!(t.player(P0).life, 20);
    }
}

/// Horizon Canopy: {T}, pay 1 life: {G} or {W}; {1}, {T}, sacrifice: draw.
#[test]
fn horizon_canopy_costs_life_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_CANOPY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &HORIZON_CANOPY).unwrap();
    let ab = mana_abilities(&s, land);
    for color in [ManaType::Green, ManaType::White] {
        let t = activate_for_mana(&s, P0, land, ab[0], Payment::default(), color).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(color), 1);
        assert_eq!(t.player(P0).life, 19);
    }
    let draw = ability_index(&s, land, "Draw a card");
    let s = resolve_top(&activate(&s, P0, land, draw, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HORIZON_CANOPY).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Nimbus Maze: {W} only with an Island, {U} only with a Plains (the types,
/// not the names: Nimbus Maze itself is neither).
#[test]
fn nimbus_maze_checks_basic_land_types() {
    let s = Scenario::new().battlefield(P0, &[NIMBUS_MAZE]).build();
    let maze = s.find_on_battlefield(P0, &NIMBUS_MAZE).unwrap();
    let ab = mana_abilities(&s, maze);
    assert!(
        activate_for_mana(&s, P0, maze, ab[0], Payment::default(), ManaType::Colorless).is_ok()
    );
    assert!(activate(&s, P0, maze, ab[1], vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, maze, ab[2], vec![], Payment::default()).is_err());
    for (land, white_ok, blue_ok) in [
        (ISLAND, true, false),
        (PLAINS, false, true),
        (HALLOWED_FOUNTAIN, true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[NIMBUS_MAZE, land])
            .build();
        let maze = s.find_on_battlefield(P0, &NIMBUS_MAZE).unwrap();
        assert_eq!(
            activate(&s, P0, maze, ab[1], vec![], Payment::default()).is_ok(),
            white_ok
        );
        assert_eq!(
            activate(&s, P0, maze, ab[2], vec![], Payment::default()).is_ok(),
            blue_ok
        );
    }
}

/// River of Tears: {U}, or {B} once you've played a land this turn, but not
/// after a land only entered (Evolving Wilds).
#[test]
fn river_of_tears_turns_black_after_a_land_play() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_OF_TEARS])
        .hand(P0, &[FOREST])
        .build();
    let river = s.find_on_battlefield(P0, &RIVER_OF_TEARS).unwrap();
    let before = activate(&s, P0, river, 0, vec![], Payment::default()).unwrap();
    assert_eq!(before.player(P0).mana_pool.get(ManaType::Blue), 1);
    let played = play_land(&s, P0, &FOREST);
    let after = activate(&played, P0, river, 0, vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Blue), 0);
    // Evolving Wilds puts a land onto the battlefield without playing it.
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_OF_TEARS, EVOLVING_WILDS])
        .library(P0, &[FOREST])
        .build();
    let river = s.find_on_battlefield(P0, &RIVER_OF_TEARS).unwrap();
    let wilds = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let i = ability_index(&s, wilds, "Search");
    let s = resolve_top(&activate(&s, P0, wilds, i, vec![], Payment::default()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let t = activate(&s, P0, river, 0, vec![], Payment::default()).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Zoetic Cavern: {T}: Add {C}; morph {2}: cast face down for {3} as a 2/2
/// creature (not played as a land), turned face up for {2}.
#[test]
fn zoetic_cavern_morphs_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[ZOETIC_CAVERN])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &ZOETIC_CAVERN).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert_eq!(s.lands_played_this_turn(P0), 0);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let id = *s.battlefield.last().unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    assert_eq!(s.object(id).unwrap().card.name, "Zoetic Cavern");
    assert_eq!(s.power(id), None);
    let i = mana_abilities(&s, id)[0];
    let t = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Colorless), 1);
}
