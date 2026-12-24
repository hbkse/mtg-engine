use crate::ids::SYMBIOSIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Symbiosis: Two target creatures each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYMBIOSIS, "Symbiosis", "{1}{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    )
}
