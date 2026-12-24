//! Outlast (rule 702.107): "[Cost], {T}: Put a +1/+1 counter on this
//! creature. Activate only as a sorcery."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 1/1 with "Outlast {W}".
fn outlaster(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{W}",
        &["Soldier"],
        1,
        1,
    )
    .with_ability(Ability::outlast("{W}"))
}

/// A 1/1 with "Outlast {W}" and "Whenever you activate this creature's
/// outlast ability, you gain 2 life."
fn herald() -> CardDefinition {
    outlaster("Herald").with_ability(
        Ability::triggered(
            Trigger::activates_outlast_of_this(),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you activate this creature's outlast ability, you gain 2 life."),
    )
}

/// Rule 702.107a: paying the cost and tapping puts a +1/+1 counter on it;
/// it can't be activated again while tapped.
#[test]
fn rule_702_107a_outlast_puts_a_counter_on_it() {
    let s = Scenario::new()
        .permanent(P0, outlaster("Outlaster"))
        .battlefield(P0, &[PLAINS, PLAINS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Outlaster").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = activate(&s, P0, id, 0, vec![], Payment::tap(&plains[..1])).unwrap();
    assert!(s.object(id).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(id), Some(2));
    assert!(activate(&s, P0, id, 0, vec![], Payment::tap(&plains[1..])).is_err());
}

/// Rule 702.107a: "Activate only as a sorcery" (602.5d): not on an
/// opponent's turn.
#[test]
fn rule_702_107a_outlast_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, outlaster("Outlaster"))
        .battlefield(P0, &[PLAINS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Outlaster").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, id, 0, vec![], Payment::tap(&plains)).is_err());
}

/// Rules 702.107a, 602.2b: "whenever you activate this creature's outlast
/// ability" triggers on its own outlast ability, not another creature's.
#[test]
fn rule_702_107a_activating_this_creatures_outlast_ability_triggers() {
    let s = Scenario::new()
        .permanent(P0, herald())
        .permanent(P0, outlaster("Other"))
        .battlefield(P0, &[PLAINS, PLAINS])
        .build();
    let herald = s.find_on_battlefield_named(P0, "Herald").unwrap();
    let other = s.find_on_battlefield_named(P0, "Other").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let life = s.player(P0).life;
    let s = activate(&s, P0, other, 0, vec![], Payment::tap(&plains[..1])).unwrap();
    assert_eq!(s.stack.len(), 1, "only the other's outlast ability");
    let s = resolve_top(&s);
    let s = activate(&s, P0, herald, 0, vec![], Payment::tap(&plains[1..])).unwrap();
    assert_eq!(s.stack.len(), 2, "the outlast ability and the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, life + 2);
    assert_eq!(
        s.object(herald)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}
