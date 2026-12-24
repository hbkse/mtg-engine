use crate::helpers::*;
use crate::ids::FIREBREATHING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Firebreathing: Enchant creature
// {R}: Enchanted creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIREBREATHING,
        "Firebreathing",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: Enchanted creature gets +1/+0 until end of turn."),
    )
}
