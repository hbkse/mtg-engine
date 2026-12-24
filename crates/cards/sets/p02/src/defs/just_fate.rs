use crate::helpers::*;
use crate::ids::JUST_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Just Fate: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUST_FATE, "Just Fate", "{2}{W}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Destroy(Objects::Target(0)),
        )
}
