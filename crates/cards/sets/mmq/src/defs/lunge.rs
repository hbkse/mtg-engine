use crate::ids::LUNGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lunge: Lunge deals 2 damage to target creature and 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUNGE, "Lunge", "{2}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::player_or_planeswalker().separate_word(),
        ],
        // Rule 120.4d: both at once.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![DamageTo::Target(0), DamageTo::Target(1)]),
            amount: Amount::Fixed(2),
        },
    )
}
