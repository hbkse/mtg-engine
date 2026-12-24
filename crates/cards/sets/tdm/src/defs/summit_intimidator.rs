use crate::ids::SUMMIT_INTIMIDATOR;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Summit Intimidator: Reach
// When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUMMIT_INTIMIDATOR,
        "Summit Intimidator",
        "{3}{R}",
        &["Yeti"],
        4,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature can't block this turn."),
    )
}
