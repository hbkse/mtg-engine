use crate::ids::LOYAL_SENTRY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Loyal Sentry: When this creature blocks a creature, destroy that creature and this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOYAL_SENTRY,
        "Loyal Sentry",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3b: once for each creature it blocks.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            // Rule 603.10a: one destroy of both, so they die simultaneously.
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                ObjectFilter::attached_self(),
            ]))),
        )
        .with_text(
            "When this creature blocks a creature, destroy that creature and this creature.",
        ),
    )
}
