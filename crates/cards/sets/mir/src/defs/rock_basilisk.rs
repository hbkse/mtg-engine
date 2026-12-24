use crate::ids::ROCK_BASILISK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Rock Basilisk: Whenever this creature blocks or becomes blocked by a non-Wall creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCK_BASILISK,
        "Rock Basilisk",
        "{4}{R}{G}",
        &["Basilisk"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature().not_subtype("Wall")),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(ObjectFilter::creature().not_subtype("Wall")),
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a non-Wall creature, destroy that creature at end of combat."),
    )
}
