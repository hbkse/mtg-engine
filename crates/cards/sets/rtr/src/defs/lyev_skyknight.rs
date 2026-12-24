use crate::helpers::*;
use crate::ids::LYEV_SKYKNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lyev Skyknight: Flying
// When this creature enters, detain target nonland permanent an opponent controls. (Until your next turn, that permanent can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYEV_SKYKNIGHT,
        "Lyev Skyknight",
        "{1}{W}{U}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, detain target nonland permanent an opponent controls.",
        ),
    )
}
