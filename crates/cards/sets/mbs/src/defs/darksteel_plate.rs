use crate::ids::DARKSTEEL_PLATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Darksteel Plate: Indestructible (Effects that say "destroy" don't destroy this Equipment.)
// Equipped creature has indestructible.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DARKSTEEL_PLATE, "Darksteel Plate", "{3}", "{2}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::Indestructible,
        ))
}
