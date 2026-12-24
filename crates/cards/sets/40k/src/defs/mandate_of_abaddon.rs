use crate::helpers::*;
use crate::ids::MANDATE_OF_ABADDON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mandate of Abaddon: Choose target creature you control. Destroy all creatures with power less than that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANDATE_OF_ABADDON, "Mandate of Abaddon", "{3}{B}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().max_power_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                }),
                -1,
            )),
        )),
    )
}
