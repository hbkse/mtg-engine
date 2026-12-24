use crate::ids::REWARDS_OF_DIVERSITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rewards of Diversity: Whenever an opponent casts a multicolored spell, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REWARDS_OF_DIVERSITY, "Rewards of Diversity", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell().multicolored()),
                vec![],
                Effect::gain_life(4),
            )
            .with_text("Whenever an opponent casts a multicolored spell, you gain 4 life."),
        )
}
