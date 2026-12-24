use crate::ids::GOREHORN_RAIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Gorehorn Raider: Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOREHORN_RAIDER,
        "Gorehorn Raider",
        "{4}{R}",
        &["Minotaur", "Pirate"],
        4,
        4,
    )
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::you_attacked_this_turn(),
        vec![TargetSpec::any_target()],
        Effect::damage(2, 0),
    ).with_text("Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any target."))
}
