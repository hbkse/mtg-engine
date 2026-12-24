//! Assist (rule 702.132): another player may pay for any amount of the
//! generic mana in the spell's total cost, before the caster pays the rest.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Relay" with assist: "You gain 3 life."
fn relay(cost: &str) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-relay"), "Test Relay", cost)
        .with_ability(Ability::assist())
        .spell(vec![], Effect::gain_life(3))
}

/// P0 has `mine` Plains and the spell in hand; P1 has `theirs` Forests.
fn game(cost: &str, mine: usize, theirs: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .card_in_hand(P0, relay(cost))
        .battlefield(P0, &vec![PLAINS; mine])
        .battlefield(P1, &vec![FOREST; theirs])
        .build();
    let card = s.find_in_hand_named(P0, "Test Relay").unwrap();
    (s, card)
}

fn assisted(with: PlayerId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Assist(with)],
        ..Payment::default()
    }
}

fn ask_for_help(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    cast_from(s, P0, card, vec![], assisted(P1))
}

fn lands(s: &GameState, player: PlayerId, n: usize) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && !o.tapped)
        .map(|o| o.id)
        .take(n)
        .collect()
}

fn untapped(s: &GameState, player: PlayerId) -> usize {
    lands(s, player, 100).len()
}

/// `player` pays `n` mana by tapping that many lands, or nothing.
fn pays(s: &GameState, player: PlayerId, n: usize) -> Result<GameState, InvalidAction> {
    let payment = (n > 0).then(|| Payment {
        times: n as u32,
        ..Payment::tap(&lands(s, player, n))
    });
    apply(
        s,
        GameAction::PayCost { player, payment },
        &ApplyFlags::NONE,
    )
}

/// Rule 702.132a: the other player says how much of the generic mana they
/// pay, then the caster pays the rest; all of it was spent to cast it.
#[test]
fn rule_702_132a_the_other_player_pays_some() {
    let (s, card) = game("{4}{W}", 3, 4);
    let s = ask_for_help(&s, card).unwrap();
    assert_eq!(
        s.pending,
        Some(Decision::Assist {
            player: P1,
            caster: P0,
            spell: card,
            generic: 4,
        })
    );
    let s = pays(&s, P1, 2).unwrap();
    assert_eq!(untapped(&s, P1), 2);
    let Some(Decision::PayAssisted {
        player: P0, mana, ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(mana.to_string(), "{2}{W}");
    let s = pays(&s, P0, 3).unwrap();
    assert_eq!(untapped(&s, P0), 0);
    assert_eq!(s.stack.len(), 1);
    let spent = &s.object(spell_at(&s, 0)).unwrap().mana_spent_to_cast;
    assert_eq!(spent.iter().filter(|m| **m == ManaType::Green).count(), 2);
    assert_eq!(spent.iter().filter(|m| **m == ManaType::White).count(), 3);
    assert_eq!(s.stack[0].controller, P0);
    assert_eq!(s.priority, Some(P0));
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rule 702.132a: they may pay nothing, all of the generic mana, and never
/// more than that, and nothing toward colored mana.
#[test]
fn rule_702_132a_any_amount_of_the_generic_mana() {
    let (s, card) = game("{2}{W}", 3, 4);
    let asked = ask_for_help(&s, card).unwrap();
    assert!(pays(&asked, P1, 3).is_err());
    let rest = |n| {
        let s = pays(&asked, P1, n).unwrap();
        match s.pending {
            Some(Decision::PayAssisted { mana, .. }) => mana.to_string(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(rest(0), "{2}{W}");
    assert_eq!(rest(2), "{W}");
}

/// Rule 734.1: a caster who doesn't pay the rest hasn't cast the spell, and
/// what the other player paid is given back.
#[test]
fn rule_734_1_not_paying_the_rest_undoes_the_cast() {
    let (start, card) = game("{4}{W}", 3, 4);
    let s = ask_for_help(&start, card).unwrap();
    let s = pays(&s, P1, 1).unwrap();
    // Four more are needed, and three lands are there.
    assert!(pays(&s, P0, 3).is_err());
    let s = pays(&s, P0, 0).unwrap();
    assert_eq!(s, start);
    // It may be cast again.
    assert!(ask_for_help(&s, card).is_ok());
}

/// Rule 702.132a: the X chosen is generic mana in the total cost.
#[test]
fn rule_702_132a_x_is_generic_mana() {
    let (s, card) = game("{X}{W}", 1, 4);
    let action = GameAction::cast(P0, card)
        .x(4)
        .payment(assisted(P1))
        .build();
    let s = apply(&s, action, &ApplyFlags::NONE).unwrap();
    let s = pays(&s, P1, 4).unwrap();
    let s = pays(&s, P0, 1).unwrap();
    assert_eq!(s.stack[0].x, 4);
}

/// Rule 702.132a: only for a spell with assist whose total cost has generic
/// mana, only another player, and the caster's mana comes after theirs.
#[test]
fn rule_702_132a_what_cant_be_asked() {
    let (s, card) = game("{W}", 1, 4);
    assert!(ask_for_help(&s, card).is_err());
    let (s, card) = game("{2}{W}", 3, 4);
    assert!(cast_from(&s, P0, card, vec![], assisted(P0)).is_err());
    let early = Payment {
        mana_sources: Payment::tap(&lands(&s, P0, 1)).mana_sources,
        ..assisted(P1)
    };
    assert!(cast_from(&s, P0, card, vec![], early).is_err());
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(ask_for_help(&s, bear).is_err());
}

/// A spell the two players can pay for together can be cast; one they can't
/// (its colored mana is the caster's to pay) can't.
#[test]
fn can_cast_counts_what_the_opponent_could_pay() {
    for (mine, theirs, castable) in [(3, 0, true), (1, 2, true), (1, 1, false), (0, 4, false)] {
        let (s, card) = game("{2}{W}", mine, theirs);
        assert_eq!(
            queries::can_cast(&s, card, false, None),
            castable,
            "{mine} and {theirs}"
        );
        let Some(action) = queries::cast_action(&s, card, false, None) else {
            continue;
        };
        apply(&s, action, &ApplyFlags::NONE).unwrap();
    }
    let (s, card) = game("{2}{W}", 1, 2);
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.assist && info.labels.assist.is_some());
}

/// Rule 601.2a: the player asked sees the spell, on the stack already, and
/// both questions are asked in words, the helper's with its limit.
#[test]
fn the_player_asked_sees_the_spell() {
    let (s, card) = game("{2}{W}", 1, 4);
    assert!(!s.visible_to(card, P1));
    let s = ask_for_help(&s, card).unwrap();
    assert!(s.visible_to(card, P1));
    let request = queries::request(&s).unwrap();
    assert!(matches!(
        request.asked,
        queries::Asked::Payment {
            any_number_of_times: true,
            most_times: Some(2),
            ..
        }
    ));
    let words = queries::pending_description(&s).unwrap();
    assert!(format!("{words:?}").contains("Test Relay"), "{words:?}");
    let auto = GameAction::PayCost {
        player: P1,
        payment: Some(Payment {
            times: 2,
            ..Payment::default()
        }),
    };
    let paid = queries::auto_payment(&s, &auto).unwrap();
    let s = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(untapped(&s, P1), 2);
}

/// Rules 601.2h / 702.132a: "if another player spent mana to cast it" is
/// true of a spell another player paid some of the mana for, and not of one
/// they were asked about and paid nothing for.
#[test]
fn rule_702_132a_another_player_spent_mana_to_cast_it() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().another_player_spent_mana()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .card_in_hand(P0, relay("{2}{W}"))
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P1, &[FOREST; 2])
        .permanent(P0, watcher)
        .build();
    let card = s.find_in_hand_named(P0, "Test Relay").unwrap();
    let asked = ask_for_help(&s, card).unwrap();
    let life = |n| {
        let s = pays(&asked, P1, n).unwrap();
        let s = pays(&s, P0, 3 - n).unwrap();
        resolve_stack(&s).player(P0).life
    };
    assert_eq!(life(1), 24);
    assert_eq!(life(0), 23);
}
