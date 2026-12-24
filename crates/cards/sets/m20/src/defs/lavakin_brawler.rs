use crate::helpers::*;
use crate::ids::LAVAKIN_BRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lavakin Brawler: Whenever this creature attacks, it gets +1/+0 until end of turn for each Elemental you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVAKIN_BRAWLER,
        "Lavakin Brawler",
        "{3}{R}",
        &["Elemental", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(ObjectFilter::permanent().you_control().subtype("Elemental")),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each Elemental you control."),
    )
}
