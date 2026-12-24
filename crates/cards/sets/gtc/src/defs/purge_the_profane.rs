use crate::helpers::*;
use crate::ids::PURGE_THE_PROFANE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Purge the Profane: Target opponent discards two cards and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PURGE_THE_PROFANE, "Purge the Profane", "{2}{W}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
