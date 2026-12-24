//! Assimilate (rule 701.72): a permanent is taken over (control, a +1/+1
//! counter) and becomes a Borg artifact creature; a permanent card from
//! another zone enters under your control as one, with the counter.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Assimilate target creature." (rule 701.72a)
fn assimilation() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Assimilation"), "Assimilation", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::assimilate(Objects::Target(0)),
    )
}

/// "Assimilate target permanent card from a graveyard." (rule 701.72b)
fn reclamation() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Reclamation"), "Reclamation", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::assimilate_card(Objects::Target(0)),
    )
}

fn assert_borg(s: &GameState, id: ObjectId) {
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Artifact), "an artifact");
    assert!(c.types.contains(&CardType::Creature), "a creature");
    assert!(c.has_subtype("Borg"));
    assert_eq!(
        s.object(id)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(1)
    );
}

/// Rule 701.72a: assimilating a permanent gains control of it, puts a
/// +1/+1 counter on it, and it becomes a Borg artifact creature (its other
/// creature types replaced).
#[test]
fn rule_701_72a_assimilating_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, assimilation())
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let spell = s.find_in_hand_named(P0, "Assimilation").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, spell)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_borg(&s, bear);
    assert!(!s.characteristics(bear).unwrap().has_subtype("Bear"));
    assert_eq!(s.power(bear), Some(3));
}

/// Rule 701.72b: assimilating a card from a graveyard puts it onto the
/// battlefield under your control with a +1/+1 counter, a Borg artifact
/// creature; it keeps its other card types and non-creature subtypes (the
/// release notes).
#[test]
fn rule_701_72b_assimilating_a_card_keeps_other_types() {
    let s = Scenario::new()
        .graveyard(P1, &[DRYAD_ARBOR])
        .card_in_hand(P0, reclamation())
        .mana(P0, ManaType::Black, 1)
        .build();
    let arbor = s.find_in_graveyard(P1, &DRYAD_ARBOR).unwrap();
    let spell = s.find_in_hand_named(P0, "Reclamation").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, spell)
            .targets(vec![Target::Object(arbor)])
            .payment(Payment::from_pool())
            .build(),
    ));
    let arbor = s
        .find_on_battlefield(P0, &DRYAD_ARBOR)
        .expect("under P0's control");
    assert_borg(&s, arbor);
    let c = s.characteristics(arbor).unwrap();
    assert!(c.types.contains(&CardType::Land), "still a land");
    assert!(c.has_subtype("Forest"), "keeps its land type");
    assert!(!c.has_subtype("Dryad"), "loses its creature type");
}
