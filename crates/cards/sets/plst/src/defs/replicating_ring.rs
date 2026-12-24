use crate::helpers::*;
use crate::ids::REPLICATING_RING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Replicating Ring: {T}: Add one mana of any color.
// At the beginning of your upkeep, put a night counter on this artifact. Then if it has eight or more night counters on it, remove all of them and create eight colorless snow artifact tokens named Replicated Ring with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    let night = || CounterKind::Named("night".into());
    let night_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(night()),
    };
    CardDefinition::artifact(REPLICATING_RING, "Replicating Ring", "{3}")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, night(), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: night_counters(),
                            n: 8,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: night(),
                                count: night_counters(),
                            },
                            Effect::create_tokens(token("khm", token_ids::REPLICATED_RING), 8),
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, put a night counter on this artifact. Then if it has eight or more night counters on it, remove all of them and create eight colorless snow artifact tokens named Replicated Ring with \"{T}: Add one mana of any color.\""),
        )
}
