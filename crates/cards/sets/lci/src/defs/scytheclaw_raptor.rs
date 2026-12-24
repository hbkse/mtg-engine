use crate::ids::SCYTHECLAW_RAPTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scytheclaw Raptor: Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCYTHECLAW_RAPTOR,
        "Scytheclaw Raptor",
        "{2}{R}",
        &["Dinosaur"],
        4,
        3,
    )
    .with_ability(
        // Two players: you cast on an opponent's turn, or an opponent casts
        // on yours.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                    condition: Condition::Not(Box::new(Condition::YourTurn)),
                },
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::Opponent, ObjectFilter::spell())),
                    condition: Condition::YourTurn,
                },
            ]),
            vec![],
            Effect::damage(4, PlayerRef::Triggering),
        )
        .with_text("Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage to them."),
    )
}
