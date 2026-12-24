//! Behaviour tests for the cards of Game Night 2019: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == player)
        .filter(|id| face_name(s, **id) == name)
        .count()
}

fn on(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

#[test]
fn rot_hulk_returns_up_to_one_zombie() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ROT_HULK])
        .graveyard(P0, &[WALKING_CORPSE, WALKING_CORPSE, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &ROT_HULK, vec![]);
    let corpses: Vec<Target> = s
        .player(P0)
        .graveyard
        .iter()
        .filter(|id| face_name(&s, **id) == "Walking Corpse")
        .map(|id| Target::Object(*id))
        .collect();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    for refused in [corpses.clone(), obj(bears)] {
        let pick = GameAction::ChooseTargets {
            player: P0,
            targets: refused,
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    let one = resolve_top(&choose_targets(&s, P0, corpses[..1].to_vec()));
    assert_eq!(named(&one, P0, "Walking Corpse"), 1);
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(named(&none, P0, "Walking Corpse"), 0);
}

/// The doubling is for your sources and for damage to the opponent alone,
/// this turn.
#[test]
fn goblin_goliath_makes_a_goblin_and_doubles_damage_to_the_opponent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GOBLIN_GOLIATH])
        .build();
    let s = resolve_stack(&play(&s, P0, &GOBLIN_GOLIATH, vec![]));
    assert_eq!(named(&s, P0, "Goblin Token"), 1);

    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[GOBLIN_GOLIATH])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .hand(P1, &[SHOCK])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &GOBLIN_GOLIATH, "double", vec![]).unwrap());
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18);
    let s = play(&s, P0, &SHOCK, obj(giant));
    assert!(on(&s, giant), "2 damage, not 4");
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 14, "their own source isn't yours");
}

#[test]
fn avatar_of_growth_costs_less_and_ramps_both_players() {
    let lands = [FOREST, ISLAND, FOREST];
    let s = Scenario::new()
        .hand(P0, &[AVATAR_OF_GROWTH])
        .library(P0, &lands)
        .library(P1, &lands)
        .mana(P0, ManaType::Green, 5)
        .build();
    let mut s = resolve_top(&play(&s, P0, &AVATAR_OF_GROWTH, vec![]));
    for (player, n) in [(P0, 2), (P1, 1)] {
        let picks = s.player(player).library[..n].to_vec();
        s = choose(&s, player, picks);
    }
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 2);
    for player in [P0, P1] {
        let forest = bf(&s, player, &FOREST);
        assert!(!s.object(forest).unwrap().tapped);
    }

    let s = Scenario::new()
        .hand(P0, &[AVATAR_OF_GROWTH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let short = try_cast(&s, P0, &AVATAR_OF_GROWTH, vec![], Payment::from_pool());
    assert!(short.is_err(), "it costs {{3}}{{G}}{{G}}");
}

/// You choose among those tied for the greatest power; it isn't a target.
#[test]
fn highcliff_felidar_destroys_a_creature_with_the_greatest_power() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HIGHCLIFF_FELIDAR])
        .battlefield(P0, &[SHIVAN_DRAGON])
        .battlefield(
            P1,
            &[HILL_GIANT, ANGLER_TURTLE, FEROCIOUS_ZHENG, GRIZZLY_BEARS],
        )
        .build();
    let turtle = bf(&s, P1, &ANGLER_TURTLE);
    let s = resolve_stack(&play(&s, P0, &HIGHCLIFF_FELIDAR, vec![]));
    assert!(!on(&s, turtle), "hexproof doesn't matter");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());

    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HIGHCLIFF_FELIDAR])
        .battlefield(P1, &[SERRA_ANGEL, FEROCIOUS_ZHENG, GRIZZLY_BEARS])
        .build();
    let (angel, zheng) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &FEROCIOUS_ZHENG));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &HIGHCLIFF_FELIDAR, vec![]));
    let weak = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, weak, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![zheng]);
    assert!(on(&s, angel) && !on(&s, zheng));
}

#[test]
fn sphinx_of_enlightenment_draws_for_both() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPHINX_OF_ENLIGHTENMENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mut s = play(&s, P0, &SPHINX_OF_ENLIGHTENMENT, vec![]);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 1));
}

/// Once for each creature attacking the player; a creature attacking you or
/// their planeswalker costs nobody anything.
#[test]
fn calculating_lich_drains_the_attacked_opponent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CALCULATING_LICH, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .permanent(P1, test_jace())
        .build();
    let jace = bf(&s, P1, &OracleId::new("test-jace"));
    let to = |card: &OracleId, target| AttackDeclaration {
        attacker: bf(&s, P0, card),
        target,
    };
    let attackers = vec![
        to(&CALCULATING_LICH, AttackTarget::Player(P1)),
        to(&GRIZZLY_BEARS, AttackTarget::Player(P1)),
        to(&SAVANNAH_LIONS, AttackTarget::Planeswalker(jace)),
    ];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert_eq!(resolve_stack(&s).player(P1).life, 18);

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CALCULATING_LICH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(attack(&s, P1, &[bears], P0).stack.is_empty());
}

/// Any source, whoever controls it, and only damage to the opponent.
#[test]
fn fiendish_duo_doubles_damage_to_the_opponent() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[FIENDISH_DUO])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
    let s = play(&s, P0, &SHOCK, obj(giant));
    assert!(on(&s, giant));
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 12, "their own source too");
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn earthshaker_giant_pumps_the_others() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EARTHSHAKER_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&play(&s, P0, &EARTHSHAKER_GIANT, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P0, &EARTHSHAKER_GIANT)), (6, 6));
}
