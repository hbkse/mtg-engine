use crate::ids::LAVA_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Lava Storm: Lava Storm deals 2 damage to each attacking creature or Lava Storm deals 2 damage to each blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAVA_STORM, "Lava Storm", "{3}{R}{R}").spell(
        vec![],
        Effect::ChoiceOf(vec![
            Effect::damage(2, DamageTo::Each(ObjectFilter::creature().attacking())),
            Effect::damage(2, DamageTo::Each(ObjectFilter::creature().is_blocking())),
        ]),
    )
}
