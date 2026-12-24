use crate::helpers::*;
use crate::ids::CROWN_OF_FLAMES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crown of Flames: Enchant creature
// {R}: Enchanted creature gets +1/+0 until end of turn.
// {R}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_FLAMES,
        "Crown of Flames",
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
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{R}: Return this Aura to its owner's hand."),
    )
}
