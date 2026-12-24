use crate::helpers::*;
use crate::ids::TIMBERLAND_RUINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Timberland Ruins: This land enters tapped.
// {T}: Add {G}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(TIMBERLAND_RUINS, "Timberland Ruins")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(sacrifice_for_any_color())
}
