use crate::helpers::*;
use crate::ids::GLASS_OF_THE_GUILDPACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Glass of the Guildpact: Multicolored creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLASS_OF_THE_GUILDPACT, "Glass of the Guildpact", "{2}").with_ability(
        Ability::anthem(creatures_you_control().multicolored(), 1, 1),
    )
}
