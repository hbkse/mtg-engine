use crate::ids::HAZARDOUS_CONDITIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Hazardous Conditions: Creatures with no counters on them get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAZARDOUS_CONDITIONS, "Hazardous Conditions", "{2}{B}{G}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(
                ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::AnyCounter))),
            ),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        },
    )
}
