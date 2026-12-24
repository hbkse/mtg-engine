//! Scourge (SCG): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Goblin Psychopath: having lost the flip, its next combat damage is dealt
/// to its controller instead.
#[test]
fn goblin_psychopath_may_turn_on_you() {
    let mut seen = [false; 2];
    for seed in 0..12 {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_PSYCHOPATH])
            .seed(seed)
            .build();
        let goblin = bf(&s, P0, &GOBLIN_PSYCHOPATH);
        let s = attack(&to_declare_attackers(&s), P0, &[goblin], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let lives = (s.player(P0).life, s.player(P1).life);
        assert!(lives == (15, 20) || lives == (20, 15));
        seen[usize::from(lives == (20, 15))] = true;
    }
    assert_eq!(seen, [true, true]);
}

/// Grip of Chaos: a spell's only target is picked again at random, among all
/// its legal ones.
#[test]
fn grip_of_chaos_scatters_single_targets() {
    let mut hit = std::collections::BTreeSet::new();
    for seed in 0..16 {
        let s = Scenario::new()
            .battlefield(P0, &[GRIP_OF_CHAOS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .seed(seed)
            .build();
        let shock = vec![Target::Player(P1)];
        let s = resolve_stack(&cast(&s, P0, &SHOCK, shock, Payment::from_pool()));
        let giant = s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage;
        hit.insert((s.player(P0).life, s.player(P1).life, giant));
    }
    let expected = [(18, 20, 0), (20, 18, 0), (20, 20, 2)];
    assert_eq!(hit, expected.into_iter().collect());
}

/// Rock Jockey and a land don't go together in one turn, either way round.
#[test]
fn rock_jockey_or_a_land() {
    let s = Scenario::new()
        .hand(P0, &[ROCK_JOCKEY, MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mountain = GameAction::play_land(P0, s.find_in_hand(P0, &MOUNTAIN).unwrap()).build();
    let landed = act(&s, mountain.clone());
    assert!(try_cast(&landed, P0, &ROCK_JOCKEY, vec![], Payment::from_pool()).is_err());
    let s = play(&s, P0, &ROCK_JOCKEY, vec![]);
    assert!(apply(&s, mountain, &ApplyFlags::NONE).is_err());
}

/// Sulfuric Vortex: 2 damage each upkeep, and nobody gains life.
#[test]
fn sulfuric_vortex_burns_and_stops_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[SULFURIC_VORTEX])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Skirk Volcanist: two Mountains for 3 damage divided among its targets.
#[test]
fn skirk_volcanist_erupts() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS, GOBLIN_PIKER])
        .hand(P0, &[SKIRK_VOLCANIST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let (bears, piker) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &GOBLIN_PIKER));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let (s, volcanist) = play_face_down(&s, P0, &SKIRK_VOLCANIST);
    let action = GameAction::TurnFaceUp {
        player: P0,
        permanent: volcanist,
        payment: Payment {
            alternative: Some(AlternativeCost::Morph),
            additional: mountains
                .into_iter()
                .map(AdditionalCost::Sacrifice)
                .collect(),
            ..Payment::default()
        },
        x: 0,
    };
    let divided = [bears, bears, piker].map(Target::Object).to_vec();
    let s = resolve_top(&choose_targets(&act(&s, action), P0, divided));
    assert!(s.permanents_controlled_by(P1).is_empty());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

/// Uncontrolled Infestation: a nonbasic land is destroyed as it's tapped.
#[test]
fn uncontrolled_infestation_eats_a_tapped_land() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPLE_OF_THE_FALSE_GOD])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[UNCONTROLLED_INFESTATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let temple = bf(&s, P0, &TEMPLE_OF_THE_FALSE_GOD);
    let mountain = vec![Target::Object(bf(&s, P0, &MOUNTAIN))];
    let infest = |targets| {
        let from_pool = Payment::from_pool();
        try_cast(&s, P0, &UNCONTROLLED_INFESTATION, targets, from_pool)
    };
    assert!(infest(mountain).is_err());
    let s = resolve_top(&infest(vec![Target::Object(temple)]).unwrap());
    let s = activate(&s, P0, temple, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &TEMPLE_OF_THE_FALSE_GOD).is_some());
}

/// Decree of Annihilation: the battlefield but enchantments, graveyards and
/// hands; not libraries.
#[test]
fn decree_of_annihilation_leaves_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, SULFURIC_VORTEX])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[SHOCK])
        .hand(P1, &[SHOCK])
        .hand(P0, &[DECREE_OF_ANNIHILATION, SHOCK])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 10)
        .build();
    let s = play(&s, P0, &DECREE_OF_ANNIHILATION, vec![]);
    assert_eq!(s.permanents().count(), 1);
    assert!(s.player(P1).graveyard.is_empty() && s.player(P1).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
    // Itself, as it's put there after it resolves.
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Pyrostatic Pillar punishes cheap spells, whoever casts them.
#[test]
fn pyrostatic_pillar_burns_cheap_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROSTATIC_PILLAR])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = Scenario::new().add_to(&s);
    let green = Payment::from_pool();
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], green));
    assert_eq!(s.player(P0).life, 18);
    let s = Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s);
    let s = resolve_stack(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
}
