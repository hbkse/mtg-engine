use crate::helpers::*;
use crate::ids::SUN_CLASP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sun Clasp: Enchant creature
// Enchanted creature gets +1/+3.
// {W}: Return enchanted creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SUN_CLASP, "Sun Clasp", "{1}{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::ReturnToHand(Objects::Attached),
            )
            .with_text("{W}: Return enchanted creature to its owner's hand."),
        )
}
