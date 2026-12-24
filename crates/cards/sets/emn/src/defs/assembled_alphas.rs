use crate::ids::ASSEMBLED_ALPHAS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Assembled Alphas: Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to that creature and 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSEMBLED_ALPHAS,
        "Assembled Alphas",
        "{5}{R}",
        &["Wolf"],
        5,
        5,
    )
    .with_ability(
        // Rule 603.7c.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(ObjectFilter::creature()),
                },
            ]),
            vec![],
            // Rule 120.4a: both amounts are dealt at the same time.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::That(That::Triggering), Amount::Fixed(3)),
                    (
                        DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                        Amount::Fixed(3),
                    ),
                ],
            ),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to that creature and 3 damage to that creature's controller."),
    )
}
