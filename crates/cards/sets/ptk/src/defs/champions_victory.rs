use crate::helpers::*;
use crate::ids::CHAMPIONS_VICTORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Champion's Victory: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Return target attacking creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAMPIONS_VICTORY, "Champion's Victory", "{U}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
