//! Rad counters (rules 122.1i, 729.1, 729.1a) and milling as an event (701.17).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn rad(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::rad())
}

/// `n` rad counters on `p`, in their upkeep.
fn irradiated(sc: Scenario, p: PlayerId, n: u32) -> GameState {
    let mut s = sc.active_player(p).turn(3).step(Step::Draw).build();
    s.player_mut(p).set_counter(CounterKind::rad(), n);
    s
}

fn to_main(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::PrecombatMain)
}

/// Rule 729.1: at the beginning of the precombat main phase of a player with
/// rad counters, they mill that many cards, and for each nonland card lose 1
/// life and a rad counter. The ability has no source.
#[test]
fn rad_counters_mill_and_nonland_cards_cost_life() {
    let s = irradiated(
        Scenario::new().library(P0, &[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS, LIGHTNING_BOLT]),
        P0,
        3,
    );
    let s = to_main(&s);
    assert_eq!(s.stack.len(), 1);
    let entry = s.stack.last().unwrap();
    assert_eq!(entry.controller, P0);
    assert!(
        matches!(entry.source, stack::StackSource::Ability { source, .. } if source == ObjectId::NONE)
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(rad(&s, P0), 1);
}

/// Rule 729.1: only for the player whose main phase it is, only the first
/// main phase, and only with a counter.
#[test]
fn rad_counters_trigger_only_in_their_players_first_main_phase() {
    let mut s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .library(P0, &[FOREST; 4])
        .library(P1, &[LIGHTNING_BOLT; 4])
        .build();
    s.player_mut(P1).set_counter(CounterKind::rad(), 1);
    let s = to_main(&s);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, rad(&s, P1)), (19, 0));
    // The postcombat main phase doesn't.
    let mut s = Scenario::new()
        .turn(3)
        .step(Step::EndOfCombat)
        .library(P0, &[LIGHTNING_BOLT; 4])
        .build();
    s.player_mut(P0).set_counter(CounterKind::rad(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Rule 701.17b: no more cards than the library holds.
#[test]
fn more_rad_counters_than_cards_in_the_library() {
    let s = irradiated(Scenario::new().library(P0, &[LIGHTNING_BOLT]), P0, 5);
    let s = resolve_top(&to_main(&s));
    assert_eq!((s.player(P0).life, rad(&s, P0)), (19, 4));
}

/// Rules 729.1a / 614.1a: "You gain life rather than lose life from
/// radiation": the cards are milled and the counters removed all the same.
/// Other life loss isn't from radiation.
#[test]
fn life_lost_from_radiation_can_be_replaced() {
    let strong = CardDefinition::creature(
        OracleId::new("test-strong"),
        "Strong",
        "{G}",
        &["Mutant"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LifeLostFromRadiation { who: Who::You },
        instead: Instead::Effect(Box::new(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::EventAmount,
        })),
    }));
    let s = irradiated(
        Scenario::new()
            .permanent(P0, strong)
            .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST]),
        P0,
        3,
    );
    let s = resolve_top(&to_main(&s));
    assert_eq!((s.player(P0).life, rad(&s, P0)), (22, 1));
    let drain = CardDefinition::instant(OracleId::new("test-drain"), "Drain", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new().card_in_hand(P0, drain).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-drain"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 702.179d: the speed ability's "only once each turn" doesn't count
/// the rad counters' ability, which has no source either; and radiation
/// during your turn isn't an opponent losing life.
#[test]
fn radiation_doesnt_use_up_the_speed_trigger() {
    let drain = CardDefinition::instant(OracleId::new("test-drain"), "Drain", "{0}").spell(
        vec![],
        Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(1),
        },
    );
    let s = irradiated(
        Scenario::new()
            .speed(P0, 1)
            .card_in_hand(P0, drain)
            .library(P0, &[LIGHTNING_BOLT; 2]),
        P0,
        1,
    );
    let s = resolve_top(&to_main(&s));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-drain"),
        vec![],
        Payment::default(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).speed, Some(2));
}

fn watcher(name: &str, trigger: Trigger) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", &["Insect"], 1, 1).with_ability(
        Ability::triggered(trigger, vec![], Effect::gain_life(1)).with_text("Milled."),
    )
}

fn each_mills(n: i32) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-mill"), "Mill", "{0}").spell(
        vec![],
        Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(n),
        },
    )
}

fn nonland() -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land)
}

/// Rules 701.17a / 603.2c: "whenever a player mills a nonland card" is once
/// for each; "whenever one or more nonland cards are milled" once for all
/// those milled at the same time, by however many players.
#[test]
fn milled_cards_trigger_each_or_together() {
    let s = Scenario::new()
        .permanent(
            P0,
            watcher(
                "each",
                Trigger::On(EventFilter::milled(Who::Any, nonland())),
            ),
        )
        .permanent(
            P0,
            watcher(
                "together",
                Trigger::OneOrMore(EventFilter::milled(Who::Any, nonland())),
            ),
        )
        .card_in_hand(P0, each_mills(2))
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .library(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-mill"),
        vec![],
        Payment::default(),
    ));
    let of = |name: &str| {
        s.stack
            .iter()
            .filter(|e| s.object(e.source_object()).unwrap().card.name == name)
            .count()
    };
    assert_eq!((of("each"), of("together")), (3, 1));
}

/// Rules 701.17a / 603.6e: the cards are milled at the same time, so an
/// ability of one of them that works in the graveyard sees the others,
/// whichever was on top. A card put into the graveyard from the library
/// another way isn't milled.
#[test]
fn a_milled_card_sees_the_cards_milled_with_it() {
    let radroach = CardDefinition::creature(
        OracleId::new("test-roach"),
        "Roach",
        "{1}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::On(EventFilter::milled(Who::Opponent, nonland())),
            Some(Condition::this_card_in_your_graveyard()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever an opponent mills a nonland card."),
    );
    let s = Scenario::new()
        .card_in_library(P1, radroach)
        .library(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, each_mills(1))
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-mill"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
}
