use crate::ids::CLERIC_OF_CHILL_DEPTHS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cleric of Chill Depths: Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLERIC_OF_CHILL_DEPTHS,
        "Cleric of Chill Depths",
        "{1}{U}",
        &["Merfolk", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
        )
        .with_text("Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step."),
    )
}
