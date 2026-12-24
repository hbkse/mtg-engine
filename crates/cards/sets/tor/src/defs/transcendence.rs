use crate::ids::TRANSCENDENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Transcendence: You don't lose the game for having 0 or less life.
// When you have 20 or more life, you lose the game.
// Whenever you lose life, you gain 2 life for each 1 life you lost. (Damage dealt to you causes you to lose life.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRANSCENDENCE, "Transcendence", "{3}{W}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
        // Rule 603.8: a state trigger.
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: 20,
                }),
                vec![],
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("When you have 20 or more life, you lose the game."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::loses_life(Who::You),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::EventAmount), 2),
                },
            )
            .with_text("Whenever you lose life, you gain 2 life for each 1 life you lost."),
        )
}
