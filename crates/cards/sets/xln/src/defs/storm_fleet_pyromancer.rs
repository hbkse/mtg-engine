use crate::ids::STORM_FLEET_PYROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Storm Fleet Pyromancer: Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_PYROMANCER,
        "Storm Fleet Pyromancer",
        "{4}{R}",
        &["Human", "Pirate", "Wizard"],
        3,
        2,
    )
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
