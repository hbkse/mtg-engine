use crate::ids::PLAGUE_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Plague Wind: Destroy all creatures you don't control. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLAGUE_WIND, "Plague Wind", "{7}{B}{B}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::creature().except(ObjectFilter::permanent().you_control()),
        )),
    )
}
