use crate::ids::CROSSWAY_VAMPIRE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Crossway Vampire: When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSWAY_VAMPIRE,
        "Crossway Vampire",
        "{1}{R}{R}",
        &["Vampire"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature can't block this turn."),
    )
}
