use crate::ids::FERAL_INVOCATION;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Feral Invocation: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FERAL_INVOCATION,
        "Feral Invocation",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
