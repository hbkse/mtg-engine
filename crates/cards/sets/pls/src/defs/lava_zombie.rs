use crate::helpers::*;
use crate::ids::LAVA_ZOMBIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;

// Lava Zombie: When this creature enters, return a black or red creature you control to its owner's hand.
// {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVA_ZOMBIE, "Lava Zombie", "{1}{B}{R}", &["Zombie"], 4, 3)
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Black).color(Color::Red),
            "When this creature enters, return a black or red creature you control to its owner's hand.",
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{2}: This creature gets +1/+0 until end of turn."),
        )
}
