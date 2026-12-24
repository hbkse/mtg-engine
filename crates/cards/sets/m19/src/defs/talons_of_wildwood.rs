use crate::helpers::*;
use crate::ids::TALONS_OF_WILDWOOD;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Talons of Wildwood: Enchant creature
// Enchanted creature gets +1/+1 and has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// {2}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TALONS_OF_WILDWOOD,
        "Talons of Wildwood",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
    .with_ability(graveyard_ability(
        vec![mana("{2}{G}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{G}: Return this card from your graveyard to your hand.",
    ))
}
