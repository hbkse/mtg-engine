use crate::helpers::*;
use crate::ids::PRICKLY_PAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Prickly Pair: When this creature enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRICKLY_PAIR,
        "Prickly Pair",
        "{2}{R}",
        &["Plant", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(create_mercenary(Amount::Fixed(1))).with_text(
            "When this creature enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
        ),
    )
}
