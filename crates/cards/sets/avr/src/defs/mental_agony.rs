use crate::helpers::*;
use crate::ids::MENTAL_AGONY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mental Agony: Target player discards two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MENTAL_AGONY, "Mental Agony", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
