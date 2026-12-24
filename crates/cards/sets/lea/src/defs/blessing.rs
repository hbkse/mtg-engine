use crate::helpers::*;
use crate::ids::BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blessing: Enchant creature
// {W}: Enchanted creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BLESSING, "Blessing", "{W}{W}", ObjectFilter::creature()).with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{W}: Enchanted creature gets +1/+1 until end of turn."),
    )
}
