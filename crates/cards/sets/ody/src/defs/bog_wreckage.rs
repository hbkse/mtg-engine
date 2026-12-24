use crate::helpers::*;
use crate::ids::BOG_WRECKAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Bog Wreckage: This land enters tapped.
// {T}: Add {B}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(BOG_WRECKAGE, "Bog Wreckage")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(sacrifice_for_any_color())
}
