use crate::helpers::*;
use crate::ids::GEMSTONE_MINE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Gemstone Mine: This land enters with three mining counters on it.
// {T}, Remove a mining counter from this land: Add one mana of any color. If there are no mining counters on this land, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::land(GEMSTONE_MINE, "Gemstone Mine")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("mining"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("mining"),
                    count: 1,
                },
            ],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("mining")),
                        },
                        n: 1,
                    })),
                    Effect::sacrifice(Objects::This),
                ),
            ]),
        ))
}
