use crate::ids::DAMN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Damn: Destroy target creature. A creature destroyed this way can't be regenerated.
// Overload {2}{W}{W} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAMN, "Damn", "{B}{B}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_overload(
            "{2}{W}{W}",
            Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
        )
}
