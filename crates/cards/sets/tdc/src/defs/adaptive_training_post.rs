use crate::helpers::*;
use crate::ids::ADAPTIVE_TRAINING_POST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Adaptive Training Post: Whenever you cast an instant or sorcery spell, if this artifact has fewer than three charge counters on it, put a charge counter on it.
// Remove three charge counters from this artifact: When you next cast an instant or sorcery spell this turn, copy it and you may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ADAPTIVE_TRAINING_POST, "Adaptive Training Post", "{2}{U}")
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                you_cast_instant_or_sorcery(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: charge_counters(),
                    n: 3,
                })),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever you cast an instant or sorcery spell, if this artifact has fewer than three charge counters on it, put a charge counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 3,
                }],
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
            .with_text("Remove three charge counters from this artifact: When you next cast an instant or sorcery spell this turn, copy it and you may choose new targets for the copy."),
        )
}
