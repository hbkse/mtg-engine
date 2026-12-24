//! Behaviour tests for the Marvel Super Heroes (MSH) lands: the gain lands,
//! the lands whose second mana ability needs "entered this turn or a basic
//! land", and the utility lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ALL_COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

/// Ability `ability` of `land` (on the battlefield in `s`) adds exactly the
/// listed colors, one mana, and taps it.
fn taps_for(s: &GameState, land: &OracleId, ability: usize, colors: &[ManaType]) {
    let id = s.find_on_battlefield(P0, land).unwrap();
    for color in ALL_COLORS {
        let result = activate_for_mana(s, P0, id, ability, Payment::from_pool(), color);
        if colors.contains(&color) {
            let next = result.unwrap_or_else(|e| panic!("{land} for {color:?}: {e}"));
            assert_eq!(next.player(P0).mana_pool.get(color), 1);
            assert_eq!(next.player(P0).mana_pool.total(), 1);
            assert!(next.object(id).unwrap().tapped);
        } else {
            assert!(result.is_err(), "{land} can't make {color:?}");
        }
    }
}

/// A gain land: "This land enters tapped. When this land enters, you gain 1
/// life. {T}: Add {A} or {B}."
fn gain_land(land: OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&land))
        .build();
    let s = play_land(&s, P0, &land);
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(s.object(id).unwrap().tapped, "{land} enters tapped");
    assert_eq!(s.stack.len(), 1, "the enters trigger is on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21, "you gain 1 life");
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    taps_for(&s, &land, 2, &colors);
}

#[test]
fn a_i_m_labs() {
    gain_land(A_I_M_LABS, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn asgardian_citadel() {
    gain_land(ASGARDIAN_CITADEL, [ManaType::Red, ManaType::White]);
}

#[test]
fn avengers_hangar() {
    gain_land(AVENGERS_HANGAR, [ManaType::White, ManaType::Blue]);
}

#[test]
fn birnin_zana_plaza() {
    gain_land(BIRNIN_ZANA_PLAZA, [ManaType::Green, ManaType::White]);
}

#[test]
fn fisk_tower() {
    gain_land(FISK_TOWER, [ManaType::White, ManaType::Black]);
}

#[test]
fn hells_kitchen() {
    gain_land(HELLS_KITCHEN, [ManaType::Black, ManaType::Red]);
}

#[test]
fn los_diablos_missile_base() {
    gain_land(LOS_DIABLOS_MISSILE_BASE, [ManaType::Red, ManaType::Green]);
}

#[test]
fn pym_technologies() {
    gain_land(PYM_TECHNOLOGIES, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn stark_industries() {
    gain_land(STARK_INDUSTRIES, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn subterranean_cavern() {
    gain_land(SUBTERRANEAN_CAVERN, [ManaType::Black, ManaType::Green]);
}

// ----- "Entered this turn or you control a basic land" -----------------------

/// "{T}: Add {C}. {T}: Add {A} or {B}. Activate only if this land entered
/// this turn or if you control a basic land.": with a basic land it makes
/// either color (and {C} always).
fn entered_or_basic_land(land: OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, &[land.clone(), PLAINS])
        .build();
    taps_for(&s, &land, 1, &colors);
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// The condition's first half: the land entered this turn, with no basic
/// land around.
#[test]
fn dark_fortress_makes_colors_the_turn_it_entered() {
    let s = Scenario::new()
        .hand(P0, &[DARK_FORTRESS])
        .battlefield(P0, &[NONBASIC])
        .build();
    let s = play_land(&s, P0, &DARK_FORTRESS);
    let fortress = s.find_on_battlefield(P0, &DARK_FORTRESS).unwrap();
    let next = activate_for_mana(&s, P0, fortress, 1, Payment::from_pool(), ManaType::Red)
        .expect("it entered this turn");
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// The condition's second half: a basic land, the land having entered
/// earlier.
#[test]
fn dark_fortress_makes_colors_with_a_basic_land() {
    entered_or_basic_land(DARK_FORTRESS, [ManaType::Black, ManaType::Red]);
}

/// Neither: an old land and no basic land (a nonbasic land doesn't count)
/// makes only {C}.
#[test]
fn dark_fortress_makes_only_colorless_otherwise() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_FORTRESS, NONBASIC])
        .build();
    let fortress = s.find_on_battlefield(P0, &DARK_FORTRESS).unwrap();
    for color in [ManaType::Black, ManaType::Red] {
        assert!(
            activate_for_mana(&s, P0, fortress, 1, Payment::from_pool(), color).is_err(),
            "no {color:?} without a basic land"
        );
    }
    let s = activate(&s, P0, fortress, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// A nonbasic land that isn't one of the tested cards.
const NONBASIC: OracleId = HELLS_KITCHEN;

#[test]
fn gathering_place() {
    entered_or_basic_land(GATHERING_PLACE, [ManaType::Green, ManaType::White]);
}

#[test]
fn gleaming_bastion() {
    entered_or_basic_land(GLEAMING_BASTION, [ManaType::White, ManaType::Blue]);
}

#[test]
fn hidden_lair() {
    entered_or_basic_land(HIDDEN_LAIR, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn training_compound() {
    entered_or_basic_land(TRAINING_COMPOUND, [ManaType::Red, ManaType::Green]);
}

// ----- Utility lands ----------------------------------------------------------

/// Avengers Tower's restricted mana casts a Hero spell but not a Villain.
#[test]
fn avengers_tower_mana_casts_only_hero_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_TOWER])
        .hand(P0, &[KID_LOKI, AERIAL_DOOMBOT])
        .build();
    let tower = s.find_on_battlefield(P0, &AVENGERS_TOWER).unwrap();
    taps_for(&s, &AVENGERS_TOWER, 1, &ALL_COLORS);
    let s = activate_for_mana(&s, P0, tower, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(
        try_cast(&s, P0, &AERIAL_DOOMBOT, vec![], Payment::from_pool()).is_err(),
        "not for a non-Hero spell"
    );
    let s = cast(&s, P0, &KID_LOKI, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Hero spell (Kid Loki is a Hero)");
}

/// ... and pays for an ability of a Hero source.
#[test]
fn avengers_tower_mana_pays_for_a_hero_ability() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AVENGERS_TOWER,
                AVENGERS_TOWER,
                BRUCE_BANNER_THE_INCREDIBLE_HULK,
            ],
        )
        .library(P0, &[FOREST, FOREST])
        .build();
    let towers: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&id| s.object(id).unwrap().card.oracle_id.as_ref() == Some(&AVENGERS_TOWER))
        .collect();
    let bruce = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let mut s = s;
    for tower in towers {
        s = activate_for_mana(&s, P0, tower, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    }
    let s = activate_x(&s, P0, bruce, 0, vec![], Payment::from_pool(), 1)
        .expect("Bruce Banner is a Hero source");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// {4}, {T}: look at three, take a Hero; the rest go to the bottom.
#[test]
fn avengers_tower_finds_a_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_TOWER])
        .library(P0, &[FOREST, KID_LOKI, AERIAL_DOOMBOT, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let tower = s.find_on_battlefield(P0, &AVENGERS_TOWER).unwrap();
    let i = ability_index(&s, tower, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, tower, i, vec![], Payment::from_pool()).unwrap());
    let loki = s.player(P0).library[1];
    let s = choose(&s, P0, vec![loki]);
    let s = order_bottom(&s);
    assert!(s.find_in_hand(P0, &KID_LOKI).is_some());
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(
        s.object(lib[0]).unwrap().card.oracle_id.as_ref(),
        Some(&ISLAND),
        "the untouched fourth card is now on top"
    );
}

/// Declining: all three go to the bottom.
#[test]
fn avengers_tower_may_take_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_TOWER])
        .library(P0, &[FOREST, KID_LOKI, AERIAL_DOOMBOT, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let tower = s.find_on_battlefield(P0, &AVENGERS_TOWER).unwrap();
    let i = ability_index(&s, tower, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, tower, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    let s = order_bottom(&s);
    assert!(s.player(P0).hand.is_empty());
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 4);
    assert_eq!(
        s.object(lib[0]).unwrap().card.oracle_id.as_ref(),
        Some(&ISLAND)
    );
}

/// Answers a pending "put on the bottom in any order" in the order given.
fn order_bottom(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        _ => s.clone(),
    }
}

/// Baxter Building: {4}, {T} for four mana in any combination of colors.
#[test]
fn baxter_building_makes_four_mana_of_any_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[BAXTER_BUILDING])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let baxter = s.find_on_battlefield(P0, &BAXTER_BUILDING).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: baxter,
            ability: 1,
            mana: vec![
                ManaType::Red,
                ManaType::Blue,
                ManaType::Blue,
                ManaType::Green,
            ],
        }],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, baxter, 1, vec![], payment).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 4);
    assert_eq!(pool.get(ManaType::Blue), 2);
    assert_eq!(pool.get(ManaType::Red), 1);
    assert_eq!(pool.get(ManaType::Green), 1);
}

/// Baxter Building draws only while you control a creature with toughness
/// 4 or greater.
#[test]
fn baxter_building_draws_with_a_tough_creature() {
    let build = |creature: OracleId| {
        Scenario::new()
            .battlefield(P0, &[BAXTER_BUILDING, creature])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build(SERRA_ANGEL);
    let baxter = s.find_on_battlefield(P0, &BAXTER_BUILDING).unwrap();
    let i = ability_index(&s, baxter, "Draw a card");
    let s = resolve_top(&activate(&s, P0, baxter, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = build(KID_LOKI);
    let baxter = s.find_on_battlefield(P0, &BAXTER_BUILDING).unwrap();
    assert!(
        activate(&s, P0, baxter, i, vec![], Payment::from_pool()).is_err(),
        "a 1/1 isn't enough"
    );
}

/// Castle Doom's colored mana casts only artifact spells.
#[test]
fn castle_doom_mana_casts_only_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_DOOM])
        .hand(P0, &[KID_LOKI, AERIAL_DOOMBOT])
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_DOOM).unwrap();
    taps_for(&s, &CASTLE_DOOM, 1, &ALL_COLORS);
    let s = activate_for_mana(&s, P0, castle, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(
        try_cast(&s, P0, &KID_LOKI, vec![], Payment::from_pool()).is_err(),
        "not for a nonartifact spell"
    );
    let s = cast(&s, P0, &AERIAL_DOOMBOT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "an artifact creature spell");
}

/// {3}, {T}, sacrifice an artifact: a Doombot.
#[test]
fn castle_doom_makes_a_doombot() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_DOOM, AERIAL_DOOMBOT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let castle = s.find_on_battlefield(P0, &CASTLE_DOOM).unwrap();
    let bot = s.find_on_battlefield(P0, &AERIAL_DOOMBOT).unwrap();
    let i = ability_index(&s, castle, "Doombot");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bot)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, castle, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &AERIAL_DOOMBOT).is_some());
    let doombot = s
        .battlefield
        .iter()
        .copied()
        .find(|&id| s.characteristics(id).unwrap().name == "Doombot")
        .expect("a Doombot token");
    assert_eq!(s.power(doombot), Some(3));
    assert_eq!(s.toughness(doombot), Some(3));
}

/// Surveillance Room: surveil 1 as it enters; {1}, {T} for any color.
#[test]
fn surveillance_room_surveils_and_filters() {
    let s = Scenario::new()
        .hand(P0, &[SURVEILLANCE_ROOM])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_top(&play_land(&s, P0, &SURVEILLANCE_ROOM));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "surveiled away");

    let s = Scenario::new()
        .battlefield(P0, &[SURVEILLANCE_ROOM])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let room = s.find_on_battlefield(P0, &SURVEILLANCE_ROOM).unwrap();
    let next = activate_for_mana(&s, P0, room, 2, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(next.player(P0).mana_pool.total(), 1, "the {{1}} was paid");
    let next = activate(&s, P0, room, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Villainous Hideout's colored mana casts only Villain spells.
#[test]
fn villainous_hideout_mana_casts_only_villain_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[VILLAINOUS_HIDEOUT])
        .hand(P0, &[AERIAL_DOOMBOT, BLUE_NON_VILLAIN])
        .build();
    let hideout = s.find_on_battlefield(P0, &VILLAINOUS_HIDEOUT).unwrap();
    taps_for(&s, &VILLAINOUS_HIDEOUT, 1, &ALL_COLORS);
    let s = activate_for_mana(&s, P0, hideout, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(
        try_cast(&s, P0, &BLUE_NON_VILLAIN, vec![], Payment::from_pool()).is_err(),
        "not for a non-Villain spell"
    );
    let s = cast(&s, P0, &AERIAL_DOOMBOT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Villain spell");
}

/// A one-mana blue creature that isn't a Villain (a Hero).
const BLUE_NON_VILLAIN: OracleId = BRUCE_BANNER_THE_INCREDIBLE_HULK;

/// {3}, {T}: target Villain you control connives.
#[test]
fn villainous_hideout_makes_a_villain_connive() {
    let s = Scenario::new()
        .battlefield(P0, &[VILLAINOUS_HIDEOUT, AERIAL_DOOMBOT, SERRA_ANGEL])
        .library(P0, &[KID_LOKI])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let hideout = s.find_on_battlefield(P0, &VILLAINOUS_HIDEOUT).unwrap();
    let bot = s.find_on_battlefield(P0, &AERIAL_DOOMBOT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, hideout, "connives");
    assert!(
        activate(
            &s,
            P0,
            hideout,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "Serra Angel isn't a Villain"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hideout,
            i,
            vec![Target::Object(bot)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, &KID_LOKI).is_some(),
        "drew and discarded"
    );
    assert_eq!(
        s.object(bot).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1,
        "a nonland card was discarded"
    );
}
