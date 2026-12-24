use crate::helpers::*;
use crate::ids::WINGSPAN_STRIDE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wingspan Stride: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
// {2}{U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WINGSPAN_STRIDE,
        "Wingspan Stride",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{2}{U}: Return this Aura to its owner's hand."),
    )
}
