use crate::helpers::*;
use crate::ids::RAVENOUS_NECROTITAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ravenous Necrotitan: Corrupted — When this creature enters, sacrifice a creature unless an opponent has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_NECROTITAN,
        "Ravenous Necrotitan",
        "{2}{B}{B}",
        &["Phyrexian", "Horror"],
        6,
        6,
    )
    .with_ability(
        // Judged as the ability resolves ("unless"), not an intervening if.
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(corrupted())),
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        ))
        .with_text("Corrupted — When this creature enters, sacrifice a creature unless an opponent has three or more poison counters."),
    )
}
