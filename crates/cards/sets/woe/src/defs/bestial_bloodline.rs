use crate::helpers::*;
use crate::ids::BESTIAL_BLOODLINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bestial Bloodline: Enchant creature
// Enchanted creature gets +2/+2.
// {4}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BESTIAL_BLOODLINE,
        "Bestial Bloodline",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(graveyard_ability(
        vec![mana("{4}{G}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{4}{G}: Return this card from your graveyard to your hand.",
    ))
}
