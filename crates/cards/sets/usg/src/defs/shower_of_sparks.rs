use crate::ids::SHOWER_OF_SPARKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shower of Sparks: Shower of Sparks deals 1 damage to target creature and 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOWER_OF_SPARKS, "Shower of Sparks", "{R}").spell(
        vec![TargetSpec::creature(), TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(1),
        },
    )
}
