use crate::ids::SAVAGE_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Savage Hunger: Enchant creature
// Enchanted creature gets +1/+0 and has trample.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SAVAGE_HUNGER,
        "Savage Hunger",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(Ability::cycling("{2}"))
}
