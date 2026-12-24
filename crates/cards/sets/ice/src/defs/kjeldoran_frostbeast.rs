use crate::ids::KJELDORAN_FROSTBEAST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Kjeldoran Frostbeast: At end of combat, destroy all creatures blocking or blocked by this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_FROSTBEAST,
        "Kjeldoran Frostbeast",
        "{3}{G}{W}",
        &["Elemental", "Beast"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::EndOfCombat, Who::Any),
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().in_combat_with_source(),
            )),
        )
        .with_text("At end of combat, destroy all creatures blocking or blocked by this creature."),
    )
}
