use crate::helpers::*;
use crate::ids::SUPPLY_RUNNERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Supply Runners: When this creature enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUPPLY_RUNNERS, "Supply Runners", "{4}{W}", &["Dog"], 2, 2)
        .with_ability(
        Ability::when_enters(plus_one(
            Objects::Matching(creatures_you_control().other()),
            1,
        ))
        .with_text(
            "When this creature enters, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
