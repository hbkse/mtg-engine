use crate::ids::HUNGRY_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hungry Flames: Hungry Flames deals 3 damage to target creature and 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNGRY_FLAMES, "Hungry Flames", "{2}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::player_or_planeswalker().separate_word(),
        ],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(3)),
                (DamageTo::Target(1), Amount::Fixed(2)),
            ],
        ),
    )
}
