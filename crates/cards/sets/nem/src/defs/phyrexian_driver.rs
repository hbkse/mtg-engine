use crate::ids::PHYREXIAN_DRIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Driver: When this creature enters, other Mercenary creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DRIVER,
        "Phyrexian Driver",
        "{2}{B}",
        &["Phyrexian", "Zombie", "Mercenary"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().subtype("Mercenary").other()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "When this creature enters, other Mercenary creatures get +1/+1 until end of turn.",
        ),
    )
}
