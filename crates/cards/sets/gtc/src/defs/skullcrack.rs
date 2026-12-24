use crate::ids::SKULLCRACK;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Skullcrack: Players can't gain life this turn. Damage can't be prevented this turn. Skullcrack deals 3 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKULLCRACK, "Skullcrack", "{1}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::cant_gain_life(Who::Any)),
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            Effect::damage(3, 0),
        ]),
    )
}
