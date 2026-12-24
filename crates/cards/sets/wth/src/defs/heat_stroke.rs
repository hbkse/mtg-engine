use crate::ids::HEAT_STROKE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Heat Stroke: At end of combat, destroy each creature that blocked or was blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEAT_STROKE, "Heat Stroke", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::EndOfCombat, Who::Any),
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature()
                    .blocked_or_blocked_by_this_turn(ObjectFilter::in_zone(FilterZone::Any)),
            )),
        )
        .with_text(
            "At end of combat, destroy each creature that blocked or was blocked this turn.",
        ),
    )
}
