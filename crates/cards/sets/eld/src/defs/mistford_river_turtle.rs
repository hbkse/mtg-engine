use crate::ids::MISTFORD_RIVER_TURTLE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mistford River Turtle: Whenever this creature attacks, another target attacking non-Human creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORD_RIVER_TURTLE,
        "Mistford River Turtle",
        "{3}{U}",
        &["Turtle"],
        1,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .not_subtype("Human")
                    .other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever this creature attacks, another target attacking non-Human creature can't be blocked this turn."),
    )
}
