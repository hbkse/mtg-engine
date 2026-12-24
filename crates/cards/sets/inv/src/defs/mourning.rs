use crate::helpers::*;
use crate::ids::MOURNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mourning: Enchant creature
// Enchanted creature gets -2/-0.
// {B}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MOURNING, "Mourning", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -2, 0))
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{B}: Return this Aura to its owner's hand."),
        )
}
