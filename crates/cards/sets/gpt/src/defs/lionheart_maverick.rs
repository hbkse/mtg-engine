use crate::helpers::*;
use crate::ids::LIONHEART_MAVERICK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Lionheart Maverick: Vigilance
// {4}{W}: This creature gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIONHEART_MAVERICK,
        "Lionheart Maverick",
        "{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("{4}{W}: This creature gets +1/+2 until end of turn."),
    )
}
