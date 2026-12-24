use crate::ids::FELL_THE_MIGHTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fell the Mighty: Destroy all creatures with power greater than target creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FELL_THE_MIGHTY, "Fell the Mighty", "{4}{W}").spell(
        vec![TargetSpec::creature()],
        // Ruling: the target's power as this resolves.
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().min_power_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                }),
                1,
            )),
        )),
    )
}
