//! Behaviour tests for the green cards first reached with Commander 2019
//! (C19): each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn beast(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Green], &["Beast"], power, toughness)
}

fn named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn tokens(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token)
        .count()
}

/// It fights as it enters; being dealt damage by that fight, it fights
/// again, and so on until it chooses nothing.
#[test]
fn apex_altisaur_goes_on_fighting() {
    let s = pool_for(Scenario::new(), P0, "{7}{G}{G}")
        .hand(P0, &[APEX_ALTISAUR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .build();
    let (bears, giant, angel) = (
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = play(&s, P0, &APEX_ALTISAUR, vec![]);
    let apex = bf(&s, P0, &APEX_ALTISAUR);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(apex).unwrap().damage, 2);
    // Enrage.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(apex).unwrap().damage, 5);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // "Up to one": the Angel is left alone.
    let s = choose_targets(&s, P0, vec![]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

/// Gone when the ability resolves, it doesn't fight.
#[test]
fn apex_altisaur_gone_deals_and_is_dealt_nothing() {
    let s = pool_for(Scenario::new(), P0, "{7}{G}{G}")
        .hand(P0, &[APEX_ALTISAUR])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &APEX_ALTISAUR, vec![]);
    let apex = bf(&s, P0, &APEX_ALTISAUR);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &UNSUMMON, vec![Target::Object(apex)]);
    let s = resolve_stack(&s);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// X times, one token at a time: the second choice may be the token the
/// first made, and each time any token may be chosen.
#[test]
fn full_flowering_populates_x_times() {
    let s = Scenario::new()
        .hand(P0, &[FULL_FLOWERING])
        .mana(P0, ManaType::Green, 5)
        .permanent(P0, beast("Big", 4, 4))
        .permanent(P0, beast("Small", 1, 1))
        .permanent(P1, beast("Theirs", 9, 9))
        .build();
    let card = s.find_in_hand(P0, &FULL_FLOWERING).unwrap();
    let cast = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(3).is_err(), "{{X}}{{X}}{{G}} with X = 3 is seven mana");
    let s2 = resolve_top(&cast(2).unwrap());
    let big = named(&s2, "Big")[0];
    let s2 = choose(&s2, P0, vec![big]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s2.pending.clone()
    else {
        panic!("the second time, got {:?}", s2.pending);
    };
    assert_eq!(candidates.len(), 3, "the new token too, never P1's");
    let small = named(&s2, "Small")[0];
    let s2 = choose(&s2, P0, vec![small]);
    assert!(s2.pending.is_none());
    assert_eq!(named(&s2, "Big").len(), 2);
    assert_eq!(named(&s2, "Small").len(), 2);
    let s0 = resolve_top(&cast(0).unwrap());
    assert!(s0.pending.is_none());
    assert_eq!(tokens(&s0, P0), 2);
}

/// Its attackers have deathtouch (its other creatures don't), and each one
/// dealing combat damage to a player draws a card.
#[test]
fn ohran_frostfang_arms_attackers_and_draws() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[OHRAN_FROSTFANG, GRIZZLY_BEARS, HILL_GIANT, GIANT_SPIDER],
        )
        .battlefield(P1, &[CRAW_WURM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (bears, giant, spider) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &GIANT_SPIDER),
    );
    let maw = bf(&s, P1, &CRAW_WURM);
    let snake = bf(&s, P0, &OHRAN_FROSTFANG);
    assert!(
        s.characteristics(snake)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
    let s = attack(&s, P0, &[bears, giant, spider], P1);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.has_keyword(snake, Keyword::Deathtouch));
    let s = block(&to_declare_blockers(&s), P1, maw, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one for each unblocked attacker"
    );
}

/// A creature card exiled from any graveyard, then populate. With no such
/// card it can't be activated, and with the target gone nothing happens.
#[test]
fn selesnya_eulogist_exiles_then_populates() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SELESNYA_EULOGIST])
            .permanent(P0, beast("Big", 4, 4))
            .graveyard(P1, graveyard)
            .card_in_hand(
                P1,
                CardDefinition::instant(OracleId::new("test-cremate"), "Test Cremate", "{0}")
                    .spell(
                        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                        Effect::exile(Objects::Target(0)),
                    ),
            )
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = position(&[GRIZZLY_BEARS, LIGHTNING_BOLT]);
    let card = |s: &GameState, id: &OracleId| Target::Object(s.find_in_graveyard(P1, id).unwrap());
    assert!(
        use_ability(
            &s,
            P0,
            &SELESNYA_EULOGIST,
            "populate",
            vec![card(&s, &LIGHTNING_BOLT)]
        )
        .is_err()
    );
    let bears = card(&s, &GRIZZLY_BEARS);
    let on_stack = use_ability(&s, P0, &SELESNYA_EULOGIST, "populate", vec![bears]).unwrap();
    let mut done = resolve_top(&on_stack);
    if done.pending.is_some() {
        let big = named(&done, "Big")[0];
        done = choose(&done, P0, vec![big]);
    }
    exiled(&done, &GRIZZLY_BEARS);
    assert_eq!(tokens(&done, P0), 2);
    // In response, the card is exiled.
    let s = act(&on_stack, GameAction::pass(P0));
    let cremate = s.find_in_hand_named(P1, "Test Cremate").unwrap();
    let s = cast_from(&s, P1, cremate, vec![bears], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(tokens(&s, P0), 1);
}

/// It counts itself, and is compared as the ability resolves.
#[test]
fn voice_of_many_draws_if_the_opponent_controls_fewer() {
    let draws = |mine: &[OracleId], theirs: &[OracleId], bolted: bool| {
        let s = pool_for(Scenario::new(), P0, "{2}{G}{G}")
            .hand(P0, &[VOICE_OF_MANY])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .unknown_library(P0, 3)
            .build();
        let mut s = play(&s, P0, &VOICE_OF_MANY, vec![]);
        if bolted {
            let voice = bf(&s, P0, &VOICE_OF_MANY);
            s = act(&s, GameAction::pass(P0));
            s = play(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(voice)]);
        }
        resolve_stack(&s).player(P0).hand.len()
    };
    assert_eq!(draws(&[], &[], false), 1);
    assert_eq!(draws(&[], &[GRIZZLY_BEARS], false), 0, "one each");
    assert_eq!(draws(&[HILL_GIANT], &[GRIZZLY_BEARS], false), 1);
    assert_eq!(draws(&[HILL_GIANT], &[GRIZZLY_BEARS], true), 0);
}

// ----- Road of Return ---------------------------------------------------------

fn in_command_zone(s: &GameState) -> Vec<ObjectId> {
    let cards = s.objects.values().filter(|o| o.zone == Zone::Command);
    cards.map(|o| o.id).collect()
}

/// The first mode returns any permanent card, a land too; outside a
/// Commander game the second does nothing, whatever is in the command zone.
#[test]
fn road_of_return_returns_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[ROAD_OF_RETURN])
        .graveyard(P0, &[FOREST, GIANT_GROWTH])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .card_in_command_zone(P0, registry::card(&HILL_GIANT).unwrap())
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &ROAD_OF_RETURN).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let cast = |mode: usize, targets: Vec<Target>| {
        let action = GameAction::cast(P0, card)
            .mode(mode)
            .targets(targets)
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    for refused in [
        s.find_in_graveyard(P0, &GIANT_GROWTH).unwrap(),
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap(),
    ] {
        assert!(cast(0, vec![Target::Object(refused)]).is_err());
    }
    let returned = resolve_top(&cast(0, vec![Target::Object(forest)]).unwrap());
    assert!(returned.find_in_hand(P0, &FOREST).is_some());
    let nothing = resolve_top(&cast(1, vec![]).unwrap());
    assert!(nothing.pending.is_none());
    assert!(nothing.player(P0).hand.is_empty());
    assert_eq!(in_command_zone(&nothing).len(), 1);
}

/// Entwined, both: with the card in the command zone a commander, it goes to
/// its owner's hand.
#[test]
fn road_of_return_entwined_brings_the_commander() {
    let position = |mana: u32| {
        Scenario::new()
            .card_in_hand(P0, with_commanders(&ROAD_OF_RETURN))
            .graveyard(P0, &[FOREST])
            .card_in_command_zone(P0, registry::card(&HILL_GIANT).unwrap())
            .card_in_command_zone(P1, registry::card(&GRIZZLY_BEARS).unwrap())
            .mana(P0, ManaType::Green, mana)
            .build()
    };
    let cast = |s: &GameState| {
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        let action = GameAction::cast(P0, s.find_in_hand(P0, &ROAD_OF_RETURN).unwrap())
            .modes(vec![0, 1])
            .targets(vec![Target::Object(forest)])
            .payment(Payment::from_pool())
            .build();
        apply(s, action, &ApplyFlags::NONE)
    };
    assert!(cast(&position(2)).is_err(), "entwine costs {{2}} more");
    let s = resolve_top(&cast(&position(4)).unwrap());
    let s = match s.pending {
        Some(_) => {
            let mine = |id: &&ObjectId| s.object(**id).unwrap().owner == P0;
            let giant = *in_command_zone(&s).iter().find(mine).unwrap();
            choose(&s, P0, vec![giant])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(in_command_zone(&s).len(), 1, "P1's stays");
}
