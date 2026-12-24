//! Replacement and prevention effects (rules 614, 615): "instead", damage
//! and life-gain modification, token and counter doubling, enters-with
//! counters, "doesn't untap" and stun counters.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn replacement_effects() {
    // Exile instead of dying.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SCORCHING_DRAGONFIRE])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCORCHING_DRAGONFIRE,
        vec![Target::Object(bear)],
        Payment::tap(&mountains),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );

    // Life gain +1.
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_VITALITY, PLAINS])
        .hand(P0, &[MOMENT_OF_TRIUMPH])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_VITALITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(angel)],
        Payment::tap(&[plains]),
    ));
    assert_eq!(s.player(P0).life, 23, "2 + 1");

    // Double damage to opponents.
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TYRANT, MOUNTAIN])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 16);

    // Doubling Season: tokens and counters.
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DRAGON_FODDER])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGON_FODDER,
        vec![],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.creatures_controlled_by(P0).len(), 4);
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, FOREST, BEAR_CUB])
        .hand(P0, &[SNAKESKIN_VEIL])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAKESKIN_VEIL,
        vec![Target::Object(bear)],
        Payment::tap(&[forest]),
    ));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );

    // Darksteel Colossus shuffles into the library instead of dying. The
    // ad-hoc edict sacrifices it, to see the shuffle-instead replacement.
    let edict = CardDefinition::sorcery(OracleId::new("test-edict"), "Edict", "{B}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::creature().you_control(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DARKSTEEL_COLOSSUS])
        .library(P0, &[FOREST])
        .battlefield(P1, &[ISLAND; 6])
        .hand(P1, &[RIVERS_REBUKE, HEROS_DOWNFALL])
        .card_in_hand(P1, edict)
        .mana(P1, ManaType::Black, 4)
        .build();
    let colossus = s.find_on_battlefield(P0, &DARKSTEEL_COLOSSUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(colossus)],
        Payment::from_pool(),
    ));
    assert!(s.object(colossus).is_some(), "indestructible");
    let edict = s.find_in_hand_named(P1, "Edict").unwrap();
    let s = resolve_top(&cast_from(&s, P1, edict, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &DARKSTEEL_COLOSSUS).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn prevention_and_doesnt_untap_and_cant_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: fog,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(s.object(fog).unwrap().damage, 0, "prevented");
    assert_eq!(s.object(bear).unwrap().damage, 0);

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[SLUMBERING_CERBERUS])
        .build();
    let mut s = s;
    let cerberus = s.find_on_battlefield(P0, &SLUMBERING_CERBERUS).unwrap();
    while s.turn.step != Step::Upkeep {
        s = apply(&s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap();
    }
    assert!(s.object(cerberus).unwrap().tapped, "doesn't untap");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[VAMPIRE_INTERLOPER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let interloper = s.find_on_battlefield(P1, &VAMPIRE_INTERLOPER).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: interloper,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }));
}

#[test]
fn stun_counters_replace_untapping() {
    // Grappling Kraken's landfall; rule 122.1d for the stun counter.
    let s = Scenario::new()
        .battlefield(P0, &[GRAPPLING_KRAKEN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .library(P1, &[FOREST; 3])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let obj = s.object(bear).unwrap();
    assert!(obj.tapped);
    assert_eq!(obj.counter(&CounterKind::Named("stun".into())), 1);
    // P1's untap step: the counter comes off instead.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    let obj = s.object(bear).unwrap();
    assert!(obj.tapped, "still tapped");
    assert_eq!(obj.counter(&CounterKind::Named("stun".into())), 0);
}

#[test]
fn liege_discarded_by_an_opponent_enters_instead() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PAINFUL_QUANDARY])
        .battlefield(P1, &[FOREST; 2])
        .hand(P1, &[BEAR_CUB, WILT_LEAF_LIEGE])
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let liege = s.find_in_hand(P1, &WILT_LEAF_LIEGE).unwrap();
    let s = choose(&s, P1, vec![liege]);
    assert!(
        s.find_on_battlefield(P1, &WILT_LEAF_LIEGE).is_some(),
        "onto the battlefield instead"
    );
    assert_eq!(s.player(P1).life, 20, "it was discarded, so no life loss");
}

#[test]
fn raid_enters_with_a_counter_only_after_attacking() {
    let cast_boarders = |attacked: bool| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .battlefield(P0, &[MOUNTAIN; 3])
            .hand(P0, &[GOBLIN_BOARDERS])
            .build();
        let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = cast(&s, P0, &GOBLIN_BOARDERS, vec![], Payment::tap(&lands));
        resolve_top(&s)
    };
    let s = cast_boarders(true);
    let goblin = s.find_on_battlefield(P0, &GOBLIN_BOARDERS).unwrap();
    assert_eq!(
        s.object(goblin)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(4), Some(3)));

    let s = cast_boarders(false);
    let goblin = s.find_on_battlefield(P0, &GOBLIN_BOARDERS).unwrap();
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(3), Some(2)));
}
