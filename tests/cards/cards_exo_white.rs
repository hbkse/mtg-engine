//! Exodus (EXO): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// `P0`'s upkeep after the opponent's turn, with `oath`'s trigger (if its
/// target exists) resolved up to its first choice.
fn oath_upkeep(scenario: Scenario) -> GameState {
    let s = scenario
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| {
        s.pending.is_some() || !s.stack.is_empty() || s.turn.step == Step::PrecombatMain
    });
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
        }
        _ if !s.stack.is_empty() => resolve_top(&s),
        _ => s,
    }
}

/// Oath of Lieges, whoever controls it: the player with fewer lands may
/// find a basic, which enters under their control.
#[test]
fn oath_of_lieges_helps_the_player_with_fewer_lands() {
    let position = |theirs: usize| {
        Scenario::new()
            .battlefield(P1, &[OATH_OF_LIEGES])
            .battlefield(P1, &vec![ISLAND; theirs])
            .battlefield(P0, &[PLAINS])
            .library(P0, &[WASTELAND, FOREST, SHOCK])
    };
    let s = oath_upkeep(position(1));
    assert_eq!(s.turn.step, Step::PrecombatMain, "no target");
    let s = oath_upkeep(position(2));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    let wasteland = find_in_library(&s, P0, &WASTELAND).unwrap();
    let pick = GameAction::ChooseObjects {
        player: P0,
        objects: vec![wasteland],
    };
    assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Cataclysm: each player keeps an artifact, a creature, an enchantment and
/// a land; one permanent may be two of them, and all the rest go at once.
#[test]
fn cataclysm_leaves_one_of_each_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CATACLYSM])
        .battlefield(P0, &[ORNITHOPTER, HILL_GIANT, PLAINS, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let thopter = find(P0, &ORNITHOPTER);
    let mut now = resolve_top(&cast(&s, P0, &CATACLYSM, vec![], Payment::from_pool()));
    // The Ornithopter as the artifact and the creature, and the Island.
    let wanted = [thopter, find(P0, &ISLAND), find(P1, &SERRA_ANGEL)];
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        player,
        ..
    }) = now.pending.clone()
    {
        let pick = wanted.iter().find(|w| candidates.contains(w)).unwrap();
        now = choose(&now, player, vec![*pick]);
    }
    let mut left = now.battlefield.clone();
    left.sort();
    let mut expected = vec![thopter, wanted[1], wanted[2], find(P1, &FOREST)];
    expected.sort();
    assert_eq!(left, expected);
}

/// Exalted Dragon attacks only by sacrificing a land.
#[test]
fn exalted_dragon_costs_a_land_to_attack() {
    let position = |land: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EXALTED_DRAGON]);
        if land {
            s.battlefield(P0, &[PLAINS]).build()
        } else {
            s.build()
        }
    };
    let bare = position(false);
    assert!(try_declare_attack(&bare, P0, &[bare.battlefield[0]], P1).is_err());
    let s = position(true);
    let (dragon, land) = (s.battlefield[0], s.battlefield[1]);
    assert!(try_declare_attack(&s, P0, &[dragon], P1).is_err());
    let attackers = vec![AttackDeclaration {
        attacker: dragon,
        target: AttackTarget::Player(P1),
    }];
    let paid = GameAction::declare_attackers(P0, attackers)
        .payment(Payment {
            additional: vec![AdditionalCost::Sacrifice(land)],
            ..Payment::default()
        })
        .build();
    let s = act(&s, paid);
    assert!(s.object(land).is_none());
}

/// Keeper of the Light: the opponent has more life as it's activated, not
/// necessarily as it resolves.
#[test]
fn keeper_of_the_light_checks_life_only_as_activated() {
    let position = |theirs| {
        plenty(Scenario::new(), P0)
            .life(P1, theirs)
            .battlefield(P0, &[KEEPER_OF_THE_LIGHT])
            .hand(P0, &[LIGHTNING_BOLT])
            .build()
    };
    let use_it = |s: &GameState| {
        let on = vec![Target::Player(P1)];
        activate(s, P0, s.battlefield[0], 0, on, Payment::from_pool())
    };
    assert!(use_it(&position(20)).is_err());
    let s = use_it(&position(21)).unwrap();
    let bolt = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool());
    assert_eq!(resolve_stack(&s).player(P0).life, 23);
}

/// Limited Resources: five lands each, then no land plays at ten.
#[test]
fn limited_resources_keeps_five_lands_each() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIMITED_RESOURCES, FOREST])
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P1, &[ISLAND; 5])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIMITED_RESOURCES,
        vec![],
        Payment::from_pool(),
    ));
    let keep = s.find_all_on_battlefield(P0, &PLAINS)[..5].to_vec();
    let mut s = choose(&s, P0, keep);
    if s.pending.is_some() {
        s = choose(&s, P1, s.find_all_on_battlefield(P1, &ISLAND));
    }
    assert_eq!(s.find_all_on_battlefield(P0, &PLAINS).len(), 5);
    assert_eq!(s.find_all_on_battlefield(P1, &ISLAND).len(), 5);
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Penance: the next damage of a black or red source, whoever it's to.
#[test]
fn penance_prevents_a_red_sources_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PENANCE, PRODIGAL_SORCERER, HILL_GIANT])
        .hand(P0, &[SHOCK, FOREST])
        .build();
    let on = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, on, Payment::from_pool());
    let shock = s.stack[0].source_object();
    let payment = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(s.player(P0).hand[0])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, s.battlefield[0], 0, vec![], payment).unwrap());
    assert_eq!(s.player(P0).library.len(), 1);
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(s.battlefield[1]), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&choose(&s, P0, vec![shock]));
    assert_eq!(s.player(P1).life, 20);
}

/// Reconnaissance: an attacker of yours leaves combat, untapped.
#[test]
fn reconnaissance_calls_an_attacker_back() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RECONNAISSANCE, HILL_GIANT])
        .build();
    let giant = s.battlefield[1];
    let s = attack(&s, P0, &[giant], P1);
    let on = vec![Target::Object(giant)];
    let s = activate(&s, P0, s.battlefield[0], 0, on, Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

/// Soltari Visionary destroys an enchantment of the player it damaged.
#[test]
fn soltari_visionary_destroys_their_enchantment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOLTARI_VISIONARY, PENANCE])
        .battlefield(P1, &[CONVALESCENCE])
        .build();
    let it = s.battlefield[0];
    let theirs = s.battlefield[2];
    let s = attack(&s, P0, &[it], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    let yours = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(s.battlefield[1])],
    };
    assert!(apply(&s, yours, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.object(theirs).is_none());
}

/// Wall of Nets: what it blocked is exiled at end of combat, and returns
/// when it leaves.
#[test]
fn wall_of_nets_catches_what_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[WALL_OF_NETS])
        .build();
    let giant = s.battlefield[0];
    let wall = s.find_on_battlefield(P1, &WALL_OF_NETS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, wall, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let s = plenty(Scenario::new().hand(P0, &[SWORDS_TO_PLOWSHARES]), P0).add_to(&s);
    let on = vec![Target::Object(wall)];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        on,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}
