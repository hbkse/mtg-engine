use crate::helpers::*;
use crate::ids::AZORIUS_ARRESTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Azorius Arrester: When this creature enters, detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_ARRESTER,
        "Azorius Arrester",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text("When this creature enters, detain target creature an opponent controls."),
    )
}
