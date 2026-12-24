use crate::ids::VIRULENT_PLAGUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Virulent Plague: Creature tokens get -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VIRULENT_PLAGUE, "Virulent Plague", "{2}{B}").with_ability(
        Ability::anthem(ObjectFilter::creature().token(true), -2, -2),
    )
}
