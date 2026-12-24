use crate::helpers::*;
use crate::ids::VIRTUOUS_VARIANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Virtuous Variant: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRTUOUS_VARIANT,
        "Virtuous Variant",
        "{2}{W}",
        &["Spider", "Human", "Hero"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on target creature you control.",
        ),
    )
}
