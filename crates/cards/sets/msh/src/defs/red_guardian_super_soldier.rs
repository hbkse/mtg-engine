use crate::ids::RED_GUARDIAN_SUPER_SOLDIER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Red Guardian, Super-Soldier: Flash
// When Red Guardian enters, destroy target creature an opponent controls that dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RED_GUARDIAN_SUPER_SOLDIER,
        "Red Guardian, Super-Soldier",
        "{2}{W}",
        &["Human", "Soldier", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .that_dealt_damage_this_turn(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Red Guardian enters, destroy target creature an opponent controls that dealt damage this turn."),
    )
}
