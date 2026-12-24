//! Behaviour tests for Commander 2016 (C16) artifacts and Ash Barrens: each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::rng::Rng;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn mana_ability(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// As many colours of mana as there are basic land types among your lands:
/// a dual land counts for two, a second Forest for nothing.
#[test]
fn prismatic_geoscope_adds_a_mana_for_each_basic_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMATIC_GEOSCOPE, TUNDRA, FOREST, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let scope = bf(&s, P0, &PRISMATIC_GEOSCOPE);
    let ability = mana_ability(&s, scope);
    let with = |mana: Vec<ManaType>| {
        let named = AdditionalCost::ManaCombination {
            source: scope,
            ability,
            mana,
        };
        let payment = Payment {
            additional: vec![named],
            ..Payment::default()
        };
        activate(&s, P0, scope, ability, vec![], payment)
    };
    use ManaType::*;
    let ok = with(vec![Red, Red, Black]).unwrap();
    assert_eq!(ok.player(P0).mana_pool.total(), 3);
    assert!(with(vec![Red, Red]).is_err());
    assert!(with(vec![Red, Red, Red, Red]).is_err());
    assert!(with(vec![Red, Red, Colorless]).is_err(), "not a color");
}

#[test]
fn prismatic_geoscope_enters_tapped() {
    let (s, scope) = cast_creature(&PRISMATIC_GEOSCOPE, "{5}");
    assert!(s.object(scope).unwrap().tapped);
}

/// A state whose next coin flip is won, or lost.
fn with_coin(s: &GameState, won: bool) -> GameState {
    let seed = (0..1000)
        .find(|seed| (Rng::new(*seed).below(2) == 0) == won)
        .unwrap();
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

/// A won flip destroys Boompile too; lands stay.
#[test]
fn boompile_blows_up_on_a_won_flip() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOMPILE, FOREST])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .build();
    let after = |won| {
        let s = use_ability(&with_coin(&s, won), P0, &BOOMPILE, "Flip a coin", vec![]);
        let s = resolve_top(&s.unwrap());
        s.permanents().count()
    };
    assert_eq!(after(true), 1);
    assert_eq!(after(false), 4);
}

/// One counter for each color spent (colorless isn't one), which it gives
/// back as mana.
#[test]
fn crystalline_crawler_counts_colors_and_turns_counters_into_mana() {
    let (s, crawler) = {
        let s = Scenario::new()
            .hand(P0, &[CRYSTALLINE_CRAWLER])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = play(&s, P0, &CRYSTALLINE_CRAWLER, vec![]);
        let id = bf(&s, P0, &CRYSTALLINE_CRAWLER);
        (s, id)
    };
    assert_eq!(pt(&s, crawler), (3, 3));
    let i = mana_ability(&s, crawler);
    let red = GameAction::activate(P0, crawler, i).mana_choice(ManaType::Red);
    let s = act(&s, red.build());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(counters(&s, crawler), 1);
    let i = ability_index(&s, crawler, "{T}: Put");
    let sick = activate(&s, P0, crawler, i, vec![], Payment::default());
    assert!(sick.is_err(), "summoning sick");
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTALLINE_CRAWLER])
        .build();
    let s = use_ability(&s, P0, &CRYSTALLINE_CRAWLER, "{T}: Put", vec![]);
    let s = resolve_top(&s.unwrap());
    assert_eq!(counters(&s, bf(&s, P0, &CRYSTALLINE_CRAWLER)), 1);
}

fn automaton_entering() -> (GameState, Vec<ObjectId>) {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARMORY_AUTOMATON, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHORT_SWORD, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[BONESPLITTER])
        .build();
    let equipment = vec![bf(&s, P0, &SHORT_SWORD), bf(&s, P1, &BONESPLITTER)];
    (play(&s, P0, &ARMORY_AUTOMATON, vec![]), equipment)
}

/// It takes Equipment off your creatures and the opponent's, all or none,
/// and they stay under their controllers' control.
#[test]
fn armory_automaton_takes_every_equipment_it_targets() {
    let (s, equipment) = automaton_entering();
    let automaton = bf(&s, P0, &ARMORY_AUTOMATON);
    let targets = equipment.iter().map(|e| Target::Object(*e)).collect();
    let asked = resolve_top(&choose_targets(&s, P0, targets));
    let s = option(&asked, P0, 1);
    assert_eq!(pt(&s, automaton), (5, 3));
    assert_eq!(s.object(equipment[1]).unwrap().controller, P1);
    let s = option(&asked, P0, 0);
    assert_eq!(pt(&s, automaton), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
}

/// Ruling: with the Automaton gone, the Equipment stays where it is.
#[test]
fn armory_automaton_gone_moves_nothing() {
    let (s, equipment) = automaton_entering();
    let automaton = bf(&s, P0, &ARMORY_AUTOMATON);
    let targets = equipment.iter().map(|e| Target::Object(*e)).collect();
    let s = choose_targets(&s, P0, targets);
    let mut s = play(&s, P0, &MURDER, vec![Target::Object(automaton)]);
    s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(equipment[0]).unwrap().attached_to, Some(bears));
    assert_eq!(s.object(equipment[1]).unwrap().attached_to, None);
}

#[test]
fn armory_automaton_triggers_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORY_AUTOMATON, BONESPLITTER])
        .step(Step::DeclareAttackers)
        .build();
    let automaton = bf(&s, P0, &ARMORY_AUTOMATON);
    let splitter = Target::Object(bf(&s, P0, &BONESPLITTER));
    let s = attack(&s, P0, &[automaton], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![splitter]));
    assert_eq!(pt(&option(&s, P0, 1), automaton), (4, 2));
}

/// +1/+1 for each color among your permanents, and the opponent can't cast
/// spells on your turn while it's on a creature.
#[test]
fn conquerors_flail_silences_the_opponent_on_your_turn() {
    let silenced = |attached: bool, active: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT])
            .active_player(active)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1);
        let s = if attached {
            s.attached(P0, &CONQUERORS_FLAIL, P0, &GRIZZLY_BEARS)
        } else {
            s.battlefield(P0, &[CONQUERORS_FLAIL])
        }
        .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let size = if attached { (4, 4) } else { (2, 2) };
        assert_eq!(pt(&s, bears), size, "green and white");
        let s = if active == P0 {
            act(&s, GameAction::pass(P0))
        } else {
            s
        };
        let face = vec![Target::Player(P0)];
        try_cast(&s, P1, &SHOCK, face, Payment::from_pool()).is_err()
    };
    assert!(silenced(true, P0));
    assert!(!silenced(true, P1));
    assert!(!silenced(false, P0));
}

#[test]
fn ash_barrens_taps_for_colorless_or_finds_a_basic() {
    let s = Scenario::new()
        .battlefield(P0, &[ASH_BARRENS])
        .hand(P0, &[ASH_BARRENS])
        .library(P0, &[TUNDRA, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let land = bf(&s, P0, &ASH_BARRENS);
    let tapped = activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&cycle(&s, P0, &ASH_BARRENS));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let tundra = find_in_library(&s, P0, &TUNDRA).unwrap();
    let no = GameAction::ChooseObjects {
        player: P0,
        objects: vec![tundra],
    };
    assert!(apply(&s, no, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}
