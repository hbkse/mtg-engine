use crate::helpers::*;
use crate::ids::ISPERIAS_SKYWATCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Isperia's Skywatch: Flying
// When this creature enters, detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISPERIAS_SKYWATCH,
        "Isperia's Skywatch",
        "{5}{U}",
        &["Vedalken", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text("When this creature enters, detain target creature an opponent controls."),
    )
}
