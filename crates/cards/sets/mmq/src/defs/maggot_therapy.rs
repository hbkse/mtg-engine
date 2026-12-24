use crate::ids::MAGGOT_THERAPY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Maggot Therapy: Flash
// Enchant creature
// Enchanted creature gets +2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MAGGOT_THERAPY,
        "Maggot Therapy",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -2))
}
