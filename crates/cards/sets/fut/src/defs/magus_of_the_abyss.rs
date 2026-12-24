use crate::ids::MAGUS_OF_THE_ABYSS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Magus of the Abyss: At the beginning of each player's upkeep, destroy target nonartifact creature that player controls of their choice. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_ABYSS,
        "Magus of the Abyss",
        "{3}{B}",
        &["Human", "Wizard"],
        4,
        3,
    )
    .with_ability(
        // The active player chooses the target among their own creatures.
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .controlled_by(ControllerFilter::ActivePlayer),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .targets_chosen_by(PlayerRef::ActivePlayer)
        .with_text("At the beginning of each player's upkeep, destroy target nonartifact creature that player controls of their choice. It can't be regenerated."),
    )
}
