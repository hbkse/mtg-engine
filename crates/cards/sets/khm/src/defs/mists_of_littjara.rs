use crate::helpers::*;
use crate::ids::MISTS_OF_LITTJARA;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mists of Littjara: Flash
// Enchant creature or Vehicle
// Enchanted creature gets -3/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MISTS_OF_LITTJARA,
        "Mists of Littjara",
        "{1}{U}",
        creature_or_vehicle(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
}
