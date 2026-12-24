use crate::helpers::*;
use crate::ids::HONOR_OF_THE_PURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Honor of the Pure: White creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HONOR_OF_THE_PURE, "Honor of the Pure", "{1}{W}").with_ability(
        Ability::anthem(creatures_you_control().color(Color::White), 1, 1),
    )
}
