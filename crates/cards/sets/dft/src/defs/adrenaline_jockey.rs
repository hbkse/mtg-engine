use crate::helpers::*;
use crate::ids::ADRENALINE_JOCKEY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Adrenaline Jockey: Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage to them.
// Whenever you activate an exhaust ability, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADRENALINE_JOCKEY,
        "Adrenaline Jockey",
        "{2}{R}",
        &["Minotaur", "Pilot"],
        3,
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
    .with_ability(
        Ability::triggered(
            Trigger::activates_exhaust(Who::You),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you activate an exhaust ability, put a +1/+1 counter on this creature."),
    )
}
