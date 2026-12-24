use crate::ids::VANISHING_VERSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vanishing Verse: Exile target monocolored permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANISHING_VERSE, "Vanishing Verse", "{W}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().monocolored())],
        Effect::exile(Objects::Target(0)),
    )
}
