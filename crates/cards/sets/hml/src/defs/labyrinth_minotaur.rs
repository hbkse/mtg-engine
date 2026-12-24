use crate::ids::LABYRINTH_MINOTAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Labyrinth Minotaur: Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABYRINTH_MINOTAUR,
        "Labyrinth Minotaur",
        "{3}{U}",
        &["Minotaur"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3b.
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
