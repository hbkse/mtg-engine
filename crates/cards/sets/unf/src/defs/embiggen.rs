use crate::helpers::*;
use crate::ids::EMBIGGEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Embiggen: Until end of turn, target non-Brushwagg creature gets +1/+1 for each supertype, card type, and subtype it has.
pub fn card() -> CardDefinition {
    let types = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::SupertypesTypesAndSubtypes,
    };
    CardDefinition::instant(EMBIGGEN, "Embiggen", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_subtype("Brushwagg"),
        )],
        Effect::Pump {
            what: Objects::Target(0),
            power: types(),
            toughness: types(),
        },
    )
}
