//! Behaviour tests for the red Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "That creature gains first strike": the other one, not the Flotilla.
#[test]
fn goblin_flotilla_helps_its_enemies_unless_paid() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_FLOTILLA, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (flotilla, bears) = (bf(&s, P0, &GOBLIN_FLOTILLA), bf(&s, P1, &GRIZZLY_BEARS));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let asked = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    for paid in [true, false] {
        let s = pay(&asked, P0, paid.then(|| Payment::tap(&[mountain])));
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[flotilla], P1));
        let s = resolve_stack(&block(&s, P1, bears, flotilla));
        assert_eq!(s.has_keyword(bears, Keyword::FirstStrike), !paid);
        assert!(!s.has_keyword(flotilla, Keyword::FirstStrike));
    }
}

#[test]
fn raiding_party_spares_two_plains_for_each_guard() {
    let s = Scenario::new()
        .battlefield(P0, &[RAIDING_PARTY, IRONCLAW_ORCS])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .build();
    let party = bf(&s, P0, &RAIDING_PARTY);
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
        .map(|o| o.id)
        .collect();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bf(&s, P0, &IRONCLAW_ORCS))],
        ..Payment::default()
    };
    let i = ability_index(&s, party, "Sacrifice an Orc");
    let s = resolve_top(&activate(&s, P0, party, i, vec![], payment).unwrap());
    let none = choose(&s, P1, vec![]);
    assert!(none.find_on_battlefield(P1, &PLAINS).is_none());
    let s = choose(&s, P1, vec![bf(&s, P1, &SAVANNAH_LIONS)]);
    let s = choose(&s, P1, vec![plains[0], plains[2]]);
    assert!(s.object(plains[0]).is_some() && s.object(plains[2]).is_some());
    assert!(s.object(plains[1]).is_none());
}

#[test]
fn goblin_kites_may_crash() {
    let mut results = vec![];
    for seed in 0..10 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GOBLIN_KITES, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(
            &use_ability(&s, P0, &GOBLIN_KITES, "flying", vec![Target::Object(bears)]).unwrap(),
        );
        assert!(s.has_keyword(bears, Keyword::Flying));
        results.push(through_end_step(&s).object(bears).is_some());
    }
    assert!(results.contains(&true) && results.contains(&false));
}
