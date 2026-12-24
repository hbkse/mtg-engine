use crate::ids::TEMPORAL_DISTORTION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Temporal Distortion: Whenever a creature or land becomes tapped, put an hourglass counter on it.
// Each permanent with an hourglass counter on it doesn't untap during its controller's untap step.
// At the beginning of each player's upkeep, remove all hourglass counters from permanents that player controls.
pub fn card() -> CardDefinition {
    let hourglass = || CounterKind::Named("hourglass".into());
    CardDefinition::enchantment(TEMPORAL_DISTORTION, "Temporal Distortion", "{3}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(
                    ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: hourglass(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature or land becomes tapped, put an hourglass counter on it."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().with_counter(hourglass()),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::Matching(ObjectFilter::permanent().triggering_player_controls()),
                    counter: hourglass(),
                    count: Amount::Fixed(i32::MAX),
                },
            )
            .with_text("At the beginning of each player's upkeep, remove all hourglass counters from permanents that player controls."),
        )
}
