use crate::ids::IRON_FIST_PULVERIZER;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron-Fist Pulverizer: Reach
// Whenever you cast your second spell each turn, this creature deals 2 damage to target opponent. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_FIST_PULVERIZER,
        "Iron-Fist Pulverizer",
        "{4}{R}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![Effect::damage(2, 0), Effect::scry(1)]),
        )
        .with_text("Whenever you cast your second spell each turn, this creature deals 2 damage to target opponent. Scry 1."),
    )
}
