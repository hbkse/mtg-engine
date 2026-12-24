use crate::ids::FEAST_OF_SANITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Feast of Sanity: Whenever you discard a card, this enchantment deals 1 damage to any target and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEAST_OF_SANITY, "Feast of Sanity", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        )
        .with_text("Whenever you discard a card, this enchantment deals 1 damage to any target and you gain 1 life."),
    )
}
