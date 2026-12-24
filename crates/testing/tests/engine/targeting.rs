//! Targets (rule 115): which objects and players are legal, targets that
//! depend on other targets or on the source, "up to" targets, dividing
//! damage, and changing a spell's targets.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn target_player_filters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[ANGEL_OF_FINALITY])
        .graveyard(P1, &[FOREST, BEAR_CUB])
        .graveyard(P0, &[OPT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_FINALITY,
        vec![],
        Payment::tap(&plains),
    ));
    let s = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(P1)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1, "own graveyard untouched");
    assert_eq!(s.exile.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[BEAR_CUB, FOREST, EXPEDITION_MAP])
        .hand(P0, &[RIVERS_REBUKE])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIVERS_REBUKE,
        vec![Target::Player(P1)],
        Payment::tap(&islands),
    ));
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn conditions_about_the_target() {
    // Scavenging Ooze: a creature card gives a counter and life; a land doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGING_OOZE, FOREST, FOREST])
        .graveyard(P1, &[BEAR_CUB, MOUNTAIN])
        .build();
    let ooze = s.find_on_battlefield(P0, &SCAVENGING_OOZE).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ooze,
            0,
            vec![Target::Object(bear)],
            Payment::tap(&forests[..1]),
        )
        .unwrap(),
    );
    assert_eq!(s.power(ooze), Some(3));
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ooze,
            0,
            vec![Target::Object(mountain)],
            Payment::tap(&forests[1..]),
        )
        .unwrap(),
    );
    assert_eq!(s.power(ooze), Some(3));
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_none(), "still exiled");

    // Hidetsugu's Second Rite: exactly 10 life.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[HIDETSUGUS_SECOND_RITE])
        .life(P1, 10)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIDETSUGUS_SECOND_RITE,
        vec![Target::Player(P1)],
        Payment::tap(&mountains),
    ));
    assert!(!s.player(P1).in_game(), "10 damage at exactly 10 life");
}

#[test]
fn dynamic_mana_value_filter_uses_the_sources_power() {
    // Alesha's raid trigger: mana value <= Alesha's power (3 after attacking).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ALESHA_WHO_LAUGHS_AT_FATE])
        .graveyard(P0, &[BEAR_CUB, RUNE_SCARRED_DEMON])
        .build();
    let alesha = s
        .find_on_battlefield(P0, &ALESHA_WHO_LAUGHS_AT_FATE)
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let demon = s.find_in_graveyard(P0, &RUNE_SCARRED_DEMON).unwrap();
    let s = attack(&s, P0, &[alesha], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.power(alesha), Some(3));
    let err = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(demon)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn different_controllers_and_draw_step_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[CATHAR_COMMANDO])
        .hand(P0, &[RUN_AWAY_TOGETHER])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let commando = s.find_on_battlefield(P1, &CATHAR_COMMANDO).unwrap();
    let err = try_cast(
        &s,
        P0,
        &RUN_AWAY_TOGETHER,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::tap(&islands),
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::IllegalTarget { index: 1, .. }),
        "{err}"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUN_AWAY_TOGETHER,
        vec![Target::Object(bear), Target::Object(commando)],
        Payment::tap(&islands),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &CATHAR_COMMANDO).is_some());

    // Dictate of Kruphix: each player draws an extra card in their draw step.
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_KRUPHIX])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw && s.stack.len() == 1
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn felidar_savior_up_to_two_other_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEAR_CUB])
        .hand(P0, &[FELIDAR_SAVIOR])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FELIDAR_SAVIOR, vec![], Payment::tap(&lands)));
    let savior = s.find_on_battlefield(P0, &FELIDAR_SAVIOR).unwrap();
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { player: P0, .. })),
        "{:?}",
        s.pending
    );

    // It can't target itself ("other").
    let err = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(savior)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }));
    // Zero targets is fine ("up to two").
    let none = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(none.stack.len(), 1);
    // One target gets the counter.
    let one = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let one = resolve_top(&one);
    assert_eq!(
        one.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(one.power(bear), Some(3));
}

#[test]
fn divided_damage_lists_each_point() {
    let mut chandra = cards::card(&CHANDRA_FLAMESHAPER).unwrap().clone();
    chandra.loyalty = Some(6);
    let s = Scenario::new()
        .permanent(P0, chandra)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, RUNE_SCARRED_DEMON])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_FLAMESHAPER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let demon = s.find_on_battlefield(P1, &RUNE_SCARRED_DEMON).unwrap();
    // Seven points isn't eight.
    let mut targets = vec![Target::Object(demon); 5];
    targets.extend([Target::Object(bear); 2]);
    assert!(matches!(
        activate(&s, P0, chandra, 2, targets.clone(), Payment::from_pool()),
        Err(InvalidAction::WrongTargetCount { .. })
    ));
    targets.push(Target::Object(bear));
    let s = resolve_top(&activate(&s, P0, chandra, 2, targets, Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "3 damage");
    assert_eq!(s.object(demon).unwrap().damage, 5);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some(),
        "untouched"
    );
}

/// Rule 601.2d: "7 damage divided as you choose among one or two targets":
/// the seven units go to at most two different targets.
#[test]
fn divided_damage_among_at_most_two_different_targets() {
    let blast = CardDefinition::sorcery(OracleId::new("test-blast"), "Blast", "{0}").spell(
        vec![TargetSpec::any_target().divided_among_at_most(7, 2)],
        Effect::damage(0, 0),
    );
    let s = Scenario::new()
        .card_in_hand(P0, blast)
        .battlefield(P1, &[BEAR_CUB, RUNE_SCARRED_DEMON])
        .build();
    let card = s.find_in_hand_named(P0, "Blast").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let demon = s.find_on_battlefield(P1, &RUNE_SCARRED_DEMON).unwrap();
    let blast = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::from_pool());
    let mut three = vec![Target::Object(demon); 5];
    three.extend([Target::Object(bear), Target::Player(P1)]);
    assert!(matches!(
        blast(three),
        Err(InvalidAction::WrongTargetCount { .. })
    ));
    let mut two = vec![Target::Player(P1); 5];
    two.extend([Target::Object(bear); 2]);
    assert!(blast(two).is_ok());
    assert!(blast(vec![Target::Object(demon); 7]).is_ok(), "one target");
}

#[test]
fn bolt_bend_changes_a_spells_target() {
    // Rule 115.7: P1's Scorching Dragonfire is redirected to P1's own creature.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, RAMPAGING_BALOTHS, MOUNTAIN])
        .battlefield(P1, &[SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SCORCHING_DRAGONFIRE])
        .hand(P0, &[BOLT_BEND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let p1_mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let p0_mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &SCORCHING_DRAGONFIRE,
        vec![Target::Object(bear)],
        Payment::tap(&p1_mountains),
    );
    let dragonfire = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    // Bolt Bend costs {R} thanks to the 6/6 Baloths (ferocious).
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOLT_BEND,
        vec![Target::Object(dragonfire)],
        Payment::tap(&[p0_mountain]),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "exiled by Dragonfire"
    );
}
