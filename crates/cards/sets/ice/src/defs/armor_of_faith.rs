use crate::helpers::*;
use crate::ids::ARMOR_OF_FAITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Armor of Faith: Enchant creature
// Enchanted creature gets +1/+1.
// {W}: Enchanted creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARMOR_OF_FAITH,
        "Armor of Faith",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{W}: Enchanted creature gets +0/+1 until end of turn."),
    )
}
