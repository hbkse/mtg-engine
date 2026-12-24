use crate::ids::GOBLIN_SHORTCUTTER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goblin Shortcutter: When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SHORTCUTTER,
        "Goblin Shortcutter",
        "{1}{R}",
        &["Goblin", "Scout"],
        2,
        1,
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
