use crate::ids::MARDU_HEART_PIERCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mardu Heart-Piercer: Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARDU_HEART_PIERCER, "Mardu Heart-Piercer", "{3}{R}", &["Human", "Archer"], 2, 3)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any target."),
    )
}
