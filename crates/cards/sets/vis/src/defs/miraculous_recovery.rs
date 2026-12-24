use crate::helpers::*;
use crate::ids::MIRACULOUS_RECOVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Miraculous Recovery: Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRACULOUS_RECOVERY, "Miraculous Recovery", "{4}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            plus_one_counter(Objects::named("entered")),
        ]),
    )
}
