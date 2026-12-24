use crate::helpers::*;
use crate::ids::HARVESTER_OF_MISERY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harvester of Misery: Menace
// When this creature enters, other creatures get -2/-2 until end of turn.
// {1}{B}, Discard this card: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTER_OF_MISERY,
        "Harvester of Misery",
        "{3}{B}{B}",
        &["Spirit"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().other()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        })
        .with_text("When this creature enters, other creatures get -2/-2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("{1}{B}, Discard this card: Target creature gets -2/-2 until end of turn."),
    )
}
