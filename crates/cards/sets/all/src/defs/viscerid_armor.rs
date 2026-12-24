use crate::helpers::*;
use crate::ids::VISCERID_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Viscerid Armor: Enchant creature
// Enchanted creature gets +1/+1.
// {1}{U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VISCERID_ARMOR,
        "Viscerid Armor",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}: Return this Aura to its owner's hand."),
    )
}
