use crate::ids::PIETY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Piety: Blocking creatures get +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIETY, "Piety", "{2}{W}").spell(
        vec![],
        // Rule 506.4: blocking is in combat and not attacking.
        Effect::Pump {
            what: Objects::Matching(
                ObjectFilter::creature()
                    .in_combat()
                    .with(Predicate::Not(Box::new(Predicate::Attacking))),
            ),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(3),
        },
    )
}
