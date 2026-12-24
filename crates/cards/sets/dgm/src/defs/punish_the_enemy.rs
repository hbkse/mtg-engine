use crate::ids::PUNISH_THE_ENEMY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Punish the Enemy: Punish the Enemy deals 3 damage to target player or planeswalker and 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNISH_THE_ENEMY, "Punish the Enemy", "{4}{R}").spell(
        vec![
            TargetSpec::player_or_planeswalker(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![Effect::damage(3, 0), Effect::damage(3, 1)]),
    )
}
