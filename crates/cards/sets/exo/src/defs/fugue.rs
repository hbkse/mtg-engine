use crate::helpers::*;
use crate::ids::FUGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Fugue: Target player discards three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FUGUE, "Fugue", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        discard_for(3, PlayerRef::Target(0)),
    )
}
