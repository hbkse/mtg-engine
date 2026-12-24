use crate::ids::GIFT_OF_GRANITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gift of Granite: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_GRANITE,
        "Gift of Granite",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
}
