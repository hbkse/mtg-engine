use crate::helpers::*;
use crate::ids::FAVORABLE_WINDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Favorable Winds: Creatures you control with flying get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FAVORABLE_WINDS, "Favorable Winds", "{1}{U}").with_ability(
        Ability::anthem(creatures_you_control().with_keyword(Keyword::Flying), 1, 1),
    )
}
