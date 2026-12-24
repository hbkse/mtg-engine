use crate::helpers::*;
use crate::ids::PRIDE_OF_THE_PERFECT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pride of the Perfect: Elves you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIDE_OF_THE_PERFECT, "Pride of the Perfect", "{3}{B}")
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().you_control().subtype("Elf"),
            2,
            0,
        ))
}
