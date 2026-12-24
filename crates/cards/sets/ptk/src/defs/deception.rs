use crate::helpers::*;
use crate::ids::DECEPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Deception: Target opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECEPTION, "Deception", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        discard_for(2, PlayerRef::Target(0)),
    )
}
