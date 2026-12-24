use crate::ids::INDOMITABLE_WILL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Indomitable Will: Flash
// Enchant creature
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INDOMITABLE_WILL,
        "Indomitable Will",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
