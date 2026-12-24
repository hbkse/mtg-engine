//! Behaviour tests for the artifacts first reached with Commander 2019
//! (C19): each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// It enters tapped; it's exiled as a cost, and the turn passes between two
/// players as before.
#[test]
fn aeon_engine_reverses_an_order_of_two() {
    let s = pool_for(Scenario::new(), P0, "{5}")
        .hand(P0, &[AEON_ENGINE])
        .build();
    let entered = play(&s, P0, &AEON_ENGINE, vec![]);
    assert!(
        entered
            .object(bf(&entered, P0, &AEON_ENGINE))
            .unwrap()
            .tapped
    );
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[AEON_ENGINE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = use_ability(&s, P0, &AEON_ENGINE, "Reverse", vec![]).unwrap();
    exiled(&s, &AEON_ENGINE);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.number == 4);
    assert_eq!(s.turn.active_player, P1);
    let s = advance_until(&s, |s| s.turn.number == 5);
    assert_eq!(s.turn.active_player, P0);
}

/// It goes only on an opponent's creature, which then has to attack.
#[test]
fn bloodthirsty_blade_goads_who_holds_it() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[BLOODTHIRSTY_BLADE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let attach =
        |s: &GameState, at: Target| use_ability(s, P0, &BLOODTHIRSTY_BLADE, "Attach", vec![at]);
    assert!(attach(&s, bears).is_err());
    let s = attach(&s, Target::Object(angel)).unwrap();
    assert!(attach(&s, Target::Object(angel)).is_err(), "as a sorcery");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, angel), (6, 4));
    assert_eq!(s.goaders(angel), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = attack(&s, P1, &[angel], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 14);
}

/// The counter comes first: one mana the first time, two the next, all of
/// one colour, at once and without the stack.
#[test]
fn empowered_autogenerator_makes_more_each_time() {
    let s = pool_for(Scenario::new(), P0, "{4}")
        .hand(P0, &[EMPOWERED_AUTOGENERATOR])
        .build();
    let s = play(&s, P0, &EMPOWERED_AUTOGENERATOR, vec![]);
    assert!(
        s.object(bf(&s, P0, &EMPOWERED_AUTOGENERATOR))
            .unwrap()
            .tapped
    );
    for before in 0..3 {
        let s = Scenario::new()
            .battlefield(P0, &[EMPOWERED_AUTOGENERATOR])
            .counters(
                P0,
                &EMPOWERED_AUTOGENERATOR,
                CounterKind::Named("charge".into()),
                before,
            )
            .build();
        let id = bf(&s, P0, &EMPOWERED_AUTOGENERATOR);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let s = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Red).unwrap();
        assert!(s.stack.is_empty());
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), before + 1);
        assert_eq!(
            s.object(id)
                .unwrap()
                .counter(&CounterKind::Named("charge".into())),
            before + 1
        );
    }
}

/// "If you created a token this turn": before it entered, and gone since,
/// both count; a token the opponent created doesn't.
#[test]
fn idol_of_oblivion_draws_after_a_token() {
    let fodder = |player: PlayerRef| {
        CardDefinition::instant(OracleId::new("test-fodder"), "Fodder", "{0}").spell(
            vec![],
            Effect::create_tokens_for(
                player,
                CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1),
                Amount::Fixed(1),
            ),
        )
    };
    let position = |player: PlayerRef| {
        let s = pool_for(Scenario::new(), P0, "{2}")
            .hand(P0, &[IDOL_OF_OBLIVION])
            .card_in_hand(P0, fodder(player))
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .build();
        let card = s.find_in_hand_named(P0, "Fodder").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = position(PlayerRef::Controller);
    let goblin = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(goblin)]);
    let s = play(&s, P0, &IDOL_OF_OBLIVION, vec![]);
    let s = resolve_top(&use_ability(&s, P0, &IDOL_OF_OBLIVION, "Draw a card", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    let theirs = play(
        &position(PlayerRef::EachOpponent),
        P0,
        &IDOL_OF_OBLIVION,
        vec![],
    );
    assert!(use_ability(&theirs, P0, &IDOL_OF_OBLIVION, "Draw a card", vec![]).is_err());
}

#[test]
fn idol_of_oblivion_becomes_an_eldrazi() {
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_OBLIVION])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = use_ability(&s, P0, &IDOL_OF_OBLIVION, "Eldrazi", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &IDOL_OF_OBLIVION).is_some());
    let s = resolve_top(&s);
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, token), (10, 10));
    let c = s.characteristics(token).unwrap();
    assert!(c.colors.is_empty() && c.has_subtype("Eldrazi"));
}

/// The opponent controls it; its controller draws and may put a land onto
/// the battlefield (untapped), then its owner does the same, on anyone's
/// turn and without playing a land.
#[test]
fn pendant_of_prosperity_serves_both_players() {
    let s = pool_for(Scenario::new(), P0, "{3}")
        .hand(P0, &[PENDANT_OF_PROSPERITY, FOREST])
        .hand(P1, &[ISLAND, GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN, SWAMP])
        .library(P1, &[PLAINS, SWAMP])
        .build();
    let s = play(&s, P0, &PENDANT_OF_PROSPERITY, vec![]);
    let pendant = bf(&s, P1, &PENDANT_OF_PROSPERITY);
    assert_eq!(s.object(pendant).unwrap().owner, P0);
    let s = Scenario::new().mana(P1, ManaType::Colorless, 2).add_to(&s);
    let i = ability_index(&s, pendant, "Draw a card");
    assert!(activate(&s, P0, pendant, i, vec![], Payment::from_pool()).is_err());
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, pendant, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let plains = s.find_in_hand(P1, &PLAINS).expect("drawn first");
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none(), "not yet");
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P1, vec![plains]);
    assert!(!s.object(bf(&s, P1, &PLAINS)).unwrap().tapped);
    let mountain = s.find_in_hand(P0, &MOUNTAIN).expect("the owner draws");
    let taken = choose(&s, P0, vec![mountain]);
    bf(&taken, P0, &MOUNTAIN);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(declined.pending.is_none() && declined.stack.is_empty());
}

/// Attacking taps it: a land from your hand (or none), or a target land card
/// from your graveyard, tapped either way.
#[test]
fn scaretiller_tills_when_it_becomes_tapped() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCARETILLER])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[ISLAND])
        .graveyard(P1, &[SWAMP])
        .build();
    let id = bf(&s, P0, &SCARETILLER);
    let s = attack(&s, P0, &[id], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let hand = resolve_top(&option(&s, P0, 0));
    let forest = hand.find_in_hand(P0, &FOREST).unwrap();
    let put = choose(&hand, P0, vec![forest]);
    assert!(put.object(bf(&put, P0, &FOREST)).unwrap().tapped);
    assert!(
        choose(&hand, P0, vec![])
            .find_in_hand(P0, &FOREST)
            .is_some()
    );
    let s = option(&s, P0, 1);
    let mut s = s;
    if s.pending.is_some() {
        let theirs = s.find_in_graveyard(P1, &SWAMP).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(theirs)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
        s = choose_targets(&s, P0, vec![Target::Object(island)]);
    }
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
}

/// A card of your choice from your hand, face down as a 2/2; a creature
/// card turns up for its mana cost.
#[test]
fn scroll_of_fate_manifests_from_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SCROLL_OF_FATE])
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &SCROLL_OF_FATE, "Manifest", vec![]).unwrap());
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let id = s.permanents().find(|o| o.face_down).unwrap().id;
    assert_eq!(pt(&s, id), (2, 2));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(pt(&s, id), (4, 4));
    // With no card in hand, nothing is manifested.
    let s = Scenario::new().battlefield(P0, &[SCROLL_OF_FATE]).build();
    let s = resolve_top(&use_ability(&s, P0, &SCROLL_OF_FATE, "Manifest", vec![]).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.permanents().count(), 1);
}
