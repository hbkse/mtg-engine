use crate::helpers::*;
use crate::ids::COMMAND_OF_UNSUMMONING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Command of Unsummoning: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Return one or two target attacking creatures to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMAND_OF_UNSUMMONING, "Command of Unsummoning", "{2}{U}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().attacking()),
                TargetSpec::object(ObjectFilter::creature().attacking()).optional(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
