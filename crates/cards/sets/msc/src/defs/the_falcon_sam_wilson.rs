use crate::helpers::*;
use crate::ids::THE_FALCON_SAM_WILSON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// The Falcon, Sam Wilson: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When The Falcon enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FALCON_SAM_WILSON,
        "The Falcon, Sam Wilson",
        "{4}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().other(),
        )))
        .with_text(
            "When The Falcon enters, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
