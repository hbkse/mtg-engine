use crate::helpers::*;
use crate::ids::GHITU_FIREBREATHING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ghitu Firebreathing: Flash
// Enchant creature
// {R}: Enchanted creature gets +1/+0 until end of turn.
// {R}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GHITU_FIREBREATHING,
        "Ghitu Firebreathing",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{R}"))],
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
            vec![Cost::Mana(cost("{R}"))],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{R}: Return this Aura to its owner's hand."),
    )
}
