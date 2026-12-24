use crate::helpers::*;
use crate::ids::RIMEFIRE_TORQUE;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Rimefire Torque: As this artifact enters, choose a creature type.
// Whenever a permanent you control of the chosen type enters, put a charge counter on this artifact.
// {T}, Remove three charge counters from this artifact: When you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIMEFIRE_TORQUE, "Rimefire Torque", "{1}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().chosen_type()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a permanent you control of the chosen type enters, put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 3,
                    },
                ],
                vec![],
                // Rule 603.7a: a delayed triggered ability; 707.10c: the
                // copy may get new targets.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("{T}, Remove three charge counters from this artifact: When you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy."),
        )
}
