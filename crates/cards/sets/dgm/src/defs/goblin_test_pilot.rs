use crate::ids::GOBLIN_TEST_PILOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Test Pilot: Flying
// {T}: This creature deals 2 damage to any target chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TEST_PILOT,
        "Goblin Test Pilot",
        "{1}{U}{R}",
        &["Goblin", "Pilot", "Wizard"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target().at_random()],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to any target chosen at random."),
    )
}
