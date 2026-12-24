use crate::ids::GHOSTLY_WINGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ghostly Wings: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
// Discard a card: Return enchanted creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GHOSTLY_WINGS,
        "Ghostly Wings",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::Attached),
        )
        .with_text("Discard a card: Return enchanted creature to its owner's hand."),
    )
}
