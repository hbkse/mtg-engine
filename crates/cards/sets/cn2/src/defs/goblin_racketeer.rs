use crate::ids::GOBLIN_RACKETEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Goblin Racketeer: Whenever this creature attacks, you may goad target creature defending player controls. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RACKETEER,
        "Goblin Racketeer",
        "{3}{R}",
        &["Goblin", "Rogue"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::goad(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature attacks, you may goad target creature defending player controls."),
    )
}
