use crate::ids::DINGUS_STAFF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Dingus Staff: Whenever a creature dies, this artifact deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DINGUS_STAFF, "Dingus Staff", "{4}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::damage(
                2,
                DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
            ),
        )
        .with_text(
            "Whenever a creature dies, this artifact deals 2 damage to that creature's controller.",
        ),
    )
}
