use crate::ids::DAY_OF_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Day of Judgment: Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAY_OF_JUDGMENT, "Day of Judgment", "{2}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}
