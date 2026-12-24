use crate::helpers::*;
use crate::ids::WAKING_NIGHTMARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Waking Nightmare: Target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAKING_NIGHTMARE, "Waking Nightmare", "{2}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
}
