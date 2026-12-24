use crate::helpers::*;
use crate::ids::PARADOX_ZONE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
// Paradox Zone: This enchantment enters with a growth counter on it.
// At the beginning of your end step, double the number of growth counters on this enchantment. Then create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of growth counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARADOX_ZONE, "Paradox Zone", "{4}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("growth"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::DoubleCounters {
                        on: Objects::This,
                        counter: Some(named("growth")),
                    },
                    // Rule 608.2h: as it last existed, if it's gone.
                    fractal_with_counters(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("growth")),
                    }),
                ]),
            )
            .with_text("At the beginning of your end step, double the number of growth counters on this enchantment. Then create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of growth counters on this enchantment."),
        )
}
