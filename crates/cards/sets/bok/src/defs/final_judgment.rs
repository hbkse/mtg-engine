use crate::ids::FINAL_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Final Judgment: Exile all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_JUDGMENT, "Final Judgment", "{4}{W}{W}").spell(
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::creature())),
    )
}
