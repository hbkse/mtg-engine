//! Echo (rule 702.30).

use crate::common::*;
use mtg_engine::*;

fn echoer(echo: Ability) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-echoer"),
        "Test Echoer",
        "{0}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(echo)
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::EchoPaid).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::gain_life(5),
        )
        .with_text("When this creature's echo cost is paid, you gain 5 life."),
    )
}

/// Casts the Test Echoer from P0's hand in turn 1 and plays to turn 3's
/// upkeep, with the echo trigger on the stack.
fn to_first_upkeep(card: CardDefinition, mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .unknown_hand(P0, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Echoer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Echoer").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = Scenario::new().mana(P0, ManaType::Red, mana).add_to(&s);
    (s, id)
}

/// Rules 702.30a / 603.4: "Echo {2}{R}": at the first upkeep after it came
/// under your control, pay or sacrifice it; paid, it stays, "when its echo
/// cost is paid" triggers (a separate ability, after), and the next upkeep
/// it doesn't trigger again.
#[test]
fn rule_702_30a_echo_paid_once() {
    let (s, id) = to_first_upkeep(echoer(Ability::echo("{2}{R}")), 3);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.stack.len(), 1, "the echo-paid trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).life, 25, "no echo the second time");
}

/// Rule 702.30a: not paying the echo cost sacrifices it.
#[test]
fn rule_702_30a_echo_unpaid_sacrifices_it() {
    let (s, id) = to_first_upkeep(echoer(Ability::echo("{2}{R}")), 3);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.object(id).is_none());
    assert!(s.find_in_graveyard_named(P0, "Test Echoer").is_some());
    assert!(s.stack.is_empty(), "the echo-paid ability doesn't trigger");
}

/// Rules 702.30a / 118.12: a non-mana echo cost ("Echo—Discard a card"),
/// and an {X} computed as it resolves ("echo {X}, where X is your life
/// total").
#[test]
fn rule_702_30a_echo_with_other_costs() {
    let discard = echoer(Ability::echo_with(
        ResolutionCost::Discard { count: 1 },
        "Echo—Discard a card.",
    ));
    let (s, id) = to_first_upkeep(discard, 0);
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Discard { .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));

    let life = echoer(Ability::echo_with(
        ResolutionCost::ManaAmount {
            amount: Amount::LifeOf(PlayerRef::Controller),
        },
        "This creature has echo {X}, where X is your life total.",
    ));
    let (s, id) = to_first_upkeep(life, 20);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost { mana, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(mana.mana_value(), 20, "X is the life total now");
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
}

/// Rule 702.30a: a permanent that came under your control during an
/// opponent's turn (it entered then) has echo at your next upkeep.
#[test]
fn rule_702_30a_echo_after_entering_on_an_opponents_turn() {
    let flash = echoer(Ability::echo("{1}")).with_ability(Ability::Keyword(Keyword::Flash));
    let s = Scenario::new()
        .card_in_hand(P0, flash)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    let card = s.find_in_hand_named(P0, "Test Echoer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Echoer").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.object(id).is_none());
}

/// Rules 702.30a / 118.9: "You may pay {0} rather than pay the echo cost
/// for permanents you control": the echo trigger offers {0} beside the
/// echo cost, and paying it is paying the echo cost ("when its echo cost
/// is paid" triggers).
#[test]
fn rule_702_30a_paying_zero_rather_than_the_echo_cost() {
    let goblin = CardDefinition::creature(
        OracleId::new("test-thick-skinned"),
        "Test Thick-Skinned",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::AlternativeEchoCost {
        filter: ObjectFilter::permanent().you_control(),
        cost: ResolutionCost::Mana {
            mana: ManaCost::parse("{0}").unwrap(),
            life: 0,
        },
    }));
    let s = Scenario::new()
        .card_in_hand(P0, echoer(Ability::echo("{2}{R}")))
        .permanent(P0, goblin)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Test Echoer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Test Echoer").unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCost { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("the echo cost or {{0}}: {:?}", s.pending)
    };
    assert_eq!(options.len(), 2);
    assert_prompt_readable("echo or {0}", &s);
    // {0}, with no mana at all.
    let s = option(&s, P0, 1);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        }) => pay(&s, P0, Some(Payment::from_pool())),
        _ => s,
    };
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.stack.len(), 1, "the echo-paid trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}
