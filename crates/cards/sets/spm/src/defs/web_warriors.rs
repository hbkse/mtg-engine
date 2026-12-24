use crate::helpers::*;
use crate::ids::WEB_WARRIORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Web-Warriors: When this creature enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEB_WARRIORS,
        "Web-Warriors",
        "{4}{G/W}",
        &["Spider", "Hero"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().other(),
        )))
        .with_text(
            "When this creature enters, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
