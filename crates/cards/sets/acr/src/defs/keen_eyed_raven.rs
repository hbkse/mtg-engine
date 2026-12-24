use crate::helpers::*;
use crate::ids::KEEN_EYED_RAVEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Keen-Eyed Raven: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEN_EYED_RAVEN,
        "Keen-Eyed Raven",
        "{2}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on another target creature you control."),
    )
}
