use crate::ids::GRASPING_GIANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Grasping Giant: Vigilance
// Whenever this creature becomes blocked by a creature, exile that creature until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRASPING_GIANT,
        "Grasping Giant",
        "{5}{W}",
        &["Giant"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            // Rule 509.3d.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::Exile {
                what: Objects::Triggering,
                until_source_leaves: true,
            },
        )
        .with_text("Whenever this creature becomes blocked by a creature, exile that creature until this creature leaves the battlefield."),
    )
}
