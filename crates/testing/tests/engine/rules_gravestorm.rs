//! Gravestorm (rule 702.69): when cast, the spell is copied once for each
//! permanent put into a graveyard from the battlefield this turn.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Gravestorm. Ping deals 1 damage to any target." for {0}.
fn ping() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-ping"), "Ping", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::gravestorm())
}

/// "Destroy target permanent" for {0}.
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Rule 702.69a: two permanents (a creature of each player's and a land)
/// went to graveyards this turn: two copies, three pings in all.
#[test]
fn rule_702_69a_copies_for_each_permanent_put_into_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .card_in_hand(P0, doom())
        .card_in_hand(P0, doom())
        .card_in_hand(P0, ping())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mut s = s;
    for victim in [bears, forest] {
        let d = s.find_in_hand_named(P0, "Doom").unwrap();
        s = resolve_top(
            &cast_from(&s, P0, d, vec![Target::Object(victim)], Payment::default()).unwrap(),
        );
    }
    let p = s.find_in_hand_named(P0, "Ping").unwrap();
    let s = settle(&cast_from(&s, P0, p, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 702.69a: none this turn: no copies.
#[test]
fn rule_702_69a_no_copies_without_any() {
    let s = Scenario::new().card_in_hand(P0, ping()).build();
    let p = s.find_in_hand_named(P0, "Ping").unwrap();
    let s = settle(&cast_from(&s, P0, p, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19);
}
