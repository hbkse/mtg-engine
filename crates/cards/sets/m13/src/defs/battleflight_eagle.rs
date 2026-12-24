use crate::helpers::*;
use crate::ids::BATTLEFLIGHT_EAGLE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Battleflight Eagle: Flying
// When this creature enters, target creature gets +2/+2 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFLIGHT_EAGLE,
        "Battleflight Eagle",
        "{4}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 2, Flying),
        )
        .with_text("When this creature enters, target creature gets +2/+2 and gains flying until end of turn."),
    )
}
