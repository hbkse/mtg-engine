//! Speed: start your engines! (rules 702.179a-f, the state-based action
//! 704.5aa) and max speed (702.178a-b).

use crate::cards::ids::STIFLE;
use crate::common::*;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

const RACER: &str = "test-racer";
const DRAIN: &str = "test-drain";

/// A 2/2 with start your engines!.
fn racer() -> CardDefinition {
    CardDefinition::creature(OracleId::new(RACER), "Racer", "{1}", &["Human"], 2, 2)
        .with_ability(Ability::start_your_engines())
}

/// "Each opponent loses 1 life."
fn drain() -> CardDefinition {
    CardDefinition::instant(OracleId::new(DRAIN), "Drain", "{B}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(1),
        },
    )
}

/// P0 casts Drain (from hand, with one black mana given now) and it
/// resolves.
fn drain_opponent(s: &GameState) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, drain())
        .mana(P0, ManaType::Black, 1)
        .add_to(s);
    let s = cast(&s, P0, &OracleId::new(DRAIN), vec![], Payment::from_pool());
    resolve_top(&s)
}

/// Whether the top of the stack is the inherent speed ability of
/// `player`: a triggered ability with no source (rule 702.179d).
fn speed_trigger_on_top(s: &GameState, player: PlayerId) -> bool {
    s.stack.last().is_some_and(|e| {
        e.triggered
            && e.controller == player
            && matches!(e.source, StackSource::Ability { source, .. } if source == ObjectId::NONE)
    })
}

/// Rules 702.179 / 702.179a-b / 704.5aa: a player who controls a permanent with
/// start your engines! and has no speed gets speed 1 as a state-based
/// action; one who doesn't has no speed.
#[test]
fn start_your_engines_gives_speed_one() {
    let s = Scenario::new().permanent(P0, racer()).build();
    assert_eq!(s.player(P0).speed, None, "no speed until something sets it");
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.player(P0).speed, Some(1));
    assert_eq!(s.player(P1).speed, None);
}

/// Rule 704.5aa: only a player with no speed; one who has some keeps it.
#[test]
fn start_your_engines_leaves_an_existing_speed() {
    let s = Scenario::new().permanent(P0, racer()).speed(P0, 3).build();
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.player(P0).speed, Some(3));
}

/// Rule 702.179d: the inherent ability has no source, is controlled by the
/// player and uses the stack; it raises their speed by 1, and triggers only
/// once each turn.
#[test]
fn speed_increases_once_each_turn_when_an_opponent_loses_life() {
    let s = Scenario::new().speed(P0, 1).build();
    let s = drain_opponent(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(speed_trigger_on_top(&s, P0), "{:?}", s.stack);
    assert_eq!(s.player(P0).speed, Some(1), "not until it resolves");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(2));
    let s = drain_opponent(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(s.player(P0).speed, Some(2));
}

/// Rule 702.179d: "during your turn": an opponent losing life on their own
/// turn doesn't raise your speed.
#[test]
fn speed_doesnt_increase_during_an_opponents_turn() {
    let s = Scenario::new().active_player(P1).speed(P0, 1).build();
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    let s = drain_opponent(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).speed, Some(1));
}

/// Rules 702.179d / 603.4: "if your speed is less than 4": at 4 it doesn't
/// trigger; and a player with no speed has no such ability.
#[test]
fn speed_doesnt_increase_past_four_or_from_none() {
    let s = Scenario::new().speed(P0, 4).build();
    let s = drain_opponent(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).speed, Some(4));
    let s = Scenario::new().build();
    let s = drain_opponent(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).speed, None);
}

/// Rule 702.179d: the ability's controller is the player, so it goes on
/// the stack in APNAP order like any of theirs, and "this ability triggers
/// only once each turn" is counted from when it triggered: countered, it
/// still doesn't trigger again that turn.
#[test]
fn a_countered_speed_ability_doesnt_trigger_again_that_turn() {
    let s = Scenario::new()
        .speed(P0, 1)
        .hand(P1, &[STIFLE])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = drain_opponent(&s);
    assert!(speed_trigger_on_top(&s, P0));
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &STIFLE,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "{:?}", s.stack);
    assert_eq!(s.player(P0).speed, Some(1));
    let s = drain_opponent(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).speed, Some(1));
}

/// Rule 702.179f: an effect that refers to a player's speed counts no
/// speed as 0.
#[test]
fn speed_amount_counts_no_speed_as_zero() {
    let rally = CardDefinition::sorcery(OracleId::new("test-rally"), "Rally", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Speed(PlayerRef::Controller),
        },
    );
    for (speed, life) in [(None, 20), (Some(3), 23)] {
        let mut sc = Scenario::new().card_in_hand(P0, rally.clone());
        if let Some(n) = speed {
            sc = sc.speed(P0, n);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-rally"),
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, life, "speed {speed:?}");
    }
}

/// Rule 702.179c: increasing the speed of a player with no speed sets it;
/// "can't reduce their speed below 1" keeps a reduced speed at 1; reducing
/// no speed leaves none.
#[test]
fn changing_speed() {
    let change = |by: i32| {
        CardDefinition::sorcery(OracleId::new("test-change"), "Change", "{0}").spell(
            vec![],
            Effect::ChangeSpeed {
                player: PlayerRef::EachPlayer,
                by,
                floor: 1,
            },
        )
    };
    let run = |by: i32, p0: Option<u32>, p1: Option<u32>| {
        let mut sc = Scenario::new().card_in_hand(P0, change(by));
        if let Some(n) = p0 {
            sc = sc.speed(P0, n);
        }
        if let Some(n) = p1 {
            sc = sc.speed(P1, n);
        }
        let s = resolve_top(&cast(
            &sc.build(),
            P0,
            &OracleId::new("test-change"),
            vec![],
            Payment::from_pool(),
        ));
        (s.player(P0).speed, s.player(P1).speed)
    };
    assert_eq!(run(2, None, Some(1)), (Some(2), Some(3)));
    assert_eq!(run(-2, Some(4), Some(2)), (Some(2), Some(1)));
    assert_eq!(run(-1, None, Some(1)), (None, Some(1)));
}

/// Rules 702.178 / 702.178a / 702.179e: "Max speed — [static]" applies only while
/// its controller's speed is 4.
#[test]
fn max_speed_static_applies_only_at_speed_four() {
    let card = CardDefinition::creature(OracleId::new("test-max"), "Max", "{1}", &["Human"], 2, 2)
        .with_ability(Ability::max_speed(Ability::anthem(
            ObjectFilter::attached_self(),
            1,
            0,
        )))
        .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Flying)));
    for (speed, power, flying) in [(3, 2, false), (4, 3, true)] {
        let s = Scenario::new()
            .permanent(P0, card.clone())
            .speed(P0, speed)
            .build();
        let id = s
            .find_on_battlefield(P0, &OracleId::new("test-max"))
            .unwrap();
        assert_eq!(s.power(id), Some(power), "speed {speed}");
        assert_eq!(s.has_keyword(id, Keyword::Flying), flying, "speed {speed}");
    }
    assert!(Condition::max_speed() == Condition::max_speed());
}

/// Rules 702.178a / 603.2: a max speed triggered ability exists only at
/// max speed, so it triggers only if its controller has max speed as the
/// event happens: reaching max speed from that same event is too late.
#[test]
fn max_speed_trigger_needs_max_speed_as_the_event_happens() {
    let card = CardDefinition::creature(
        OracleId::new("test-leech"),
        "Leech",
        "{1}",
        &["Leech"],
        1,
        1,
    )
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::loses_life(Who::Opponent),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever an opponent loses life, you gain 1 life."),
    ));
    let s = Scenario::new()
        .permanent(P0, card.clone())
        .speed(P0, 3)
        .build();
    let s = drain_opponent(&s);
    assert!(speed_trigger_on_top(&s, P0));
    assert_eq!(s.stack.len(), 1, "the max speed ability didn't trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(4));
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new().permanent(P0, card).speed(P0, 4).build();
    let s = drain_opponent(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(
        s.stack[0].text.as_deref(),
        Some("Max speed — Whenever an opponent loses life, you gain 1 life.")
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 702.178a: a max speed activated ability can be activated only at
/// max speed.
#[test]
fn max_speed_activated_ability_needs_max_speed() {
    let card = CardDefinition::artifact(OracleId::new("test-column"), "Column", "{1}")
        .with_ability(Ability::max_speed(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(2))
                .with_text("{T}: You gain 2 life."),
        ));
    let s = Scenario::new()
        .permanent(P0, card.clone())
        .speed(P0, 3)
        .build();
    let id = s
        .find_on_battlefield(P0, &OracleId::new("test-column"))
        .unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::default()).is_err());
    let s = Scenario::new().permanent(P0, card).speed(P0, 4).build();
    let id = s
        .find_on_battlefield(P0, &OracleId::new("test-column"))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 702.178a: a max speed mana ability can be activated only at max
/// speed, also while paying a cost with it.
#[test]
fn max_speed_mana_ability_needs_max_speed() {
    let raceway = CardDefinition::artifact(OracleId::new("test-raceway"), "Raceway", "{1}")
        .with_ability(Ability::max_speed(Ability::tap_for_mana(
            ManaType::Colorless,
        )));
    let bolt = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{1}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(1),
        },
    );
    for (speed, ok) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .permanent(P0, raceway.clone())
            .card_in_hand(P0, bolt.clone())
            .speed(P0, speed)
            .build();
        let id = s
            .find_on_battlefield(P0, &OracleId::new("test-raceway"))
            .unwrap();
        assert_eq!(
            activate(&s, P0, id, 0, vec![], Payment::default()).is_ok(),
            ok,
            "activating at speed {speed}"
        );
        assert_eq!(
            try_cast(
                &s,
                P0,
                &OracleId::new("test-zap"),
                vec![],
                Payment::tap(&[id])
            )
            .is_ok(),
            ok,
            "paying with it at speed {speed}"
        );
    }
}

/// Rule 702.178b: a max speed ability granting an ability that works from
/// the graveyard works there too, by its owner's speed.
#[test]
fn max_speed_graveyard_ability() {
    let card = CardDefinition::creature(
        OracleId::new("test-surveyor"),
        "Surveyor",
        "{1}",
        &["Cat"],
        2,
        2,
    )
    .with_ability(Ability::max_speed(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap()), Cost::ExileThis],
                vec![],
                Effect::draw(1),
            )
        })
        .with_text("{1}, Exile this card from your graveyard: Draw a card."),
    ));
    let build = |speed: u32| {
        Scenario::new()
            .card_in_graveyard(P0, card.clone())
            .library(P0, &[])
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Colorless, 1)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.player(P0).graveyard[0];
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let id = s.player(P0).graveyard[0];
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
}

/// Rule 702.178b: "Max speed — You may cast this card from your
/// graveyard" works from the graveyard, by its owner's speed.
#[test]
fn max_speed_cast_from_graveyard() {
    let card = CardDefinition::enchantment(OracleId::new("test-wheel"), "Wheel", "{1}")
        .with_ability(Ability::start_your_engines())
        .with_ability(Ability::max_speed(Ability::CastFromGraveyardWithCosts(
            vec![],
        )));
    let build = |speed: u32| {
        Scenario::new()
            .card_in_graveyard(P0, card.clone())
            .mana(P0, ManaType::Colorless, 1)
            .speed(P0, speed)
            .build()
    };
    let s = build(3);
    let id = s.player(P0).graveyard[0];
    assert!(cast_from(&s, P0, id, vec![], Payment::from_pool()).is_err());
    let s = build(4);
    let id = s.player(P0).graveyard[0];
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &OracleId::new("test-wheel"))
            .is_some()
    );
}

/// Rules 702.179d / 603.4: "if your speed is less than 4" is checked again
/// as the ability resolves: reaching 4 in response, it does nothing.
#[test]
fn the_speed_ability_rechecks_its_condition_on_resolution() {
    let boost = CardDefinition::instant(OracleId::new("test-boost"), "Boost", "{0}")
        .spell(vec![], Effect::change_speed(PlayerRef::Controller, 1, 0));
    let s = Scenario::new().speed(P0, 3).card_in_hand(P0, boost).build();
    let s = drain_opponent(&s);
    assert!(speed_trigger_on_top(&s, P0));
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-boost"),
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(4));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).speed, Some(4));
}

/// Rule 702.179d: with speed, an opponent losing life to combat damage
/// raises it too (120.3a: damage to a player is life loss).
#[test]
fn combat_damage_raises_speed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, racer())
        .speed(P0, 2)
        .build();
    let racer = s.find_on_battlefield(P0, &OracleId::new(RACER)).unwrap();
    let s = attack(&s, P0, &[racer], P1);
    let s = advance_until(&s, |s| s.player(P1).life == 18);
    assert!(speed_trigger_on_top(&s, P0));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(3));
}
