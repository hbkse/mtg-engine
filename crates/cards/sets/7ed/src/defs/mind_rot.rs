use crate::helpers::*;
use crate::ids::MIND_ROT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Mind Rot: Target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_ROT, "Mind Rot", "{2}{B}").spell(
        vec![TargetSpec::player()],
        discard_for(2, PlayerRef::Target(0)),
    )
}
