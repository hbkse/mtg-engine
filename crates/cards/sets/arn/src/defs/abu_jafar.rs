use crate::ids::ABU_JAFAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Abu Ja'far: When this creature dies, destroy all creatures blocking or blocked by it. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABU_JAFAR, "Abu Ja'far", "{W}", &["Human"], 0, 1).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(
                ObjectFilter::creature().in_combat_with_source(),
            )),
        )
        .with_text("When this creature dies, destroy all creatures blocking or blocked by it. They can't be regenerated."),
    )
}
