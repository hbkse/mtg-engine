use crate::helpers::*;
use crate::ids::CAVERN_THOCTAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Cavern Thoctar: {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAVERN_THOCTAR, "Cavern Thoctar", "{5}{G}", &["Beast"], 5, 5)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
        )
}
