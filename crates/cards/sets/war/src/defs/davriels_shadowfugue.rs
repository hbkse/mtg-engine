use crate::helpers::*;
use crate::ids::DAVRIELS_SHADOWFUGUE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Davriel's Shadowfugue: Target player discards two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAVRIELS_SHADOWFUGUE, "Davriel's Shadowfugue", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
