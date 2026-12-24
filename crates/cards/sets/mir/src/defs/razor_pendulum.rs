use crate::ids::RAZOR_PENDULUM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Razor Pendulum: At the beginning of each player's end step, if that player has 5 or less life, this artifact deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAZOR_PENDULUM, "Razor Pendulum", "{4}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::ActivePlayer),
                n: 6,
            })),
            vec![],
            Effect::damage(2, DamageTo::Players(PlayerRef::ActivePlayer)),
        )
        .with_text("At the beginning of each player's end step, if that player has 5 or less life, this artifact deals 2 damage to that player."),
    )
}
