use crate::helpers::*;
use crate::ids::CHAIN_OF_SMOG;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain of Smog: Target player discards two cards. That player may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAIN_OF_SMOG, "Chain of Smog", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::may_copy_this_spell(PlayerRef::Target(0)),
        ]),
    )
}
