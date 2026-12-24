use crate::ids::STAFF_OF_NIN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Staff of Nin: At the beginning of your upkeep, draw a card.
// {T}: This artifact deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_NIN, "Staff of Nin", "{6}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::draw(1))
                .with_text("At the beginning of your upkeep, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This artifact deals 1 damage to any target."),
        )
}
