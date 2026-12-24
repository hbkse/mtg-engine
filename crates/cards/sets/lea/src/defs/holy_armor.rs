use crate::helpers::*;
use crate::ids::HOLY_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Holy Armor: Enchant creature
// Enchanted creature gets +0/+2.
// {W}: Enchanted creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(HOLY_ARMOR, "Holy Armor", "{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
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
