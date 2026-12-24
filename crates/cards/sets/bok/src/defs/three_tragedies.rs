use crate::helpers::*;
use crate::ids::THREE_TRAGEDIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Three Tragedies: Target player discards three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THREE_TRAGEDIES, "Three Tragedies", "{3}{B}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player()],
            discard_for(3, PlayerRef::Target(0)),
        )
}
