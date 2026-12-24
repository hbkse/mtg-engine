use crate::ids::INFERNAL_MEDUSA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Infernal Medusa: Whenever this creature blocks a creature, destroy that creature at end of combat.
// Whenever this creature becomes blocked by a non-Wall creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNAL_MEDUSA,
        "Infernal Medusa",
        "{3}{B}{B}",
        &["Gorgon"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks a creature, destroy that creature at end of combat."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(ObjectFilter::creature().not_subtype("Wall")),
            },
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature becomes blocked by a non-Wall creature, destroy that creature at end of combat."),
    )
}
