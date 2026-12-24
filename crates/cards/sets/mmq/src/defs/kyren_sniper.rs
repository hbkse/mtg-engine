use crate::ids::KYREN_SNIPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kyren Sniper: At the beginning of your upkeep, you may have this creature deal 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KYREN_SNIPER, "Kyren Sniper", "{2}{R}", &["Goblin"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::Optional {
                    effect: Box::new(Effect::damage(1, 0)),
                },
            )
            .with_text("At the beginning of your upkeep, you may have this creature deal 1 damage to target player or planeswalker."),
        )
}
