use crate::helpers::*;
use crate::ids::TAXI_DRIVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Taxi Driver: {1}, {T}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAXI_DRIVER,
        "Taxi Driver",
        "{1}{R}",
        &["Human", "Pilot"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("{1}, {T}: Target creature gains haste until end of turn."),
    )
}
