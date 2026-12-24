use crate::helpers::*;
use crate::ids::SCORCHING_WINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scorching Winds: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Scorching Winds deals 1 damage to each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCORCHING_WINDS, "Scorching Winds", "{R}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().attacking()),
                amount: Amount::Fixed(1),
            },
        )
}
