use crate::helpers::*;
use crate::ids::SHIMMERING_WINGS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shimmering Wings: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature has flying. (It can't be blocked except by creatures with flying or reach.)
// {U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIMMERING_WINGS,
        "Shimmering Wings",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{U}: Return this Aura to its owner's hand."),
    )
}
