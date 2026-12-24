//! Behaviour tests for the colorless Betrayers of Kamigawa (BOK) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

/// Umezawa's Jitte: counters for any combat damage; the mode is chosen as
/// it's activated.
#[test]
fn umezawas_jitte_counts_and_spends() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &UMEZAWAS_JITTE, P0, &HILL_GIANT)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let jitte = on(&s, P0, &UMEZAWAS_JITTE);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let charge = CounterKind::Named("charge".into());
    let s = resolve_stack(&hit_unblocked(&s, giant));
    assert_eq!(s.object(jitte).unwrap().counter(&charge), 2);
    let i = ability_index(&s, jitte, "Remove a charge counter");
    let mode = |m, targets: Vec<Target>| {
        let action = GameAction::activate(P0, jitte, i).targets(targets).mode(m);
        resolve_top(&act(&s, action.build()))
    };
    let pumped = mode(0, vec![]);
    assert_eq!(
        (pumped.power(giant), pumped.toughness(giant)),
        (Some(5), Some(5))
    );
    assert_eq!(pumped.object(jitte).unwrap().counter(&charge), 1);
    assert_eq!(mode(1, vec![Target::Object(bears)]).power(bears), Some(1));
    assert_eq!(mode(2, vec![]).player(P0).life, 22);
}
