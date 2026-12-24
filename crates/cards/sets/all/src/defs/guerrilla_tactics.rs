use crate::ids::GUERRILLA_TACTICS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Guerrilla Tactics: Guerrilla Tactics deals 2 damage to any target.
// When a spell or ability an opponent controls causes you to discard this card, it deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUERRILLA_TACTICS, "Guerrilla Tactics", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                vec![TargetSpec::any_target()],
                Effect::damage(4, 0),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, it deals 4 damage to any target."),
        )
}
