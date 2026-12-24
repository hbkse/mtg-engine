use crate::helpers::*;
use crate::ids::BIOMASS_MUTATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Biomass Mutation: Creatures you control have base power and toughness X/X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BIOMASS_MUTATION, "Biomass Mutation", "{X}{G/U}{G/U}").spell(
        vec![],
        // Rule 611.2c: the creatures you control as it resolves.
        Effect::set_base_power_toughness(
            Objects::Matching(creatures_you_control()),
            Amount::X,
            Amount::X,
            true,
        ),
    )
}
