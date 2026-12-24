use crate::ids::ARMS_OF_HADAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arms of Hadar: Creatures target player controls get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARMS_OF_HADAR, "Arms of Hadar", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            -2,
            -2,
        ),
    )
}
