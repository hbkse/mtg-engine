use crate::helpers::*;
use crate::ids::CONVICTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Conviction: Enchant creature
// Enchanted creature gets +1/+3.
// {W}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CONVICTION, "Conviction", "{1}{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{W}: Return this Aura to its owner's hand."),
        )
}
