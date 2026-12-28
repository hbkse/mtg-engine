use crate::ids::PUNISH_THE_ENEMY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Punish the Enemy: Punish the Enemy deals 3 damage to target player or planeswalker and 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNISH_THE_ENEMY, "Punish the Enemy", "{4}{R}").spell(
        vec![
            TargetSpec::player_or_planeswalker(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(3)),
                (DamageTo::Target(1), Amount::Fixed(3)),
            ],
        ),
    )
}
