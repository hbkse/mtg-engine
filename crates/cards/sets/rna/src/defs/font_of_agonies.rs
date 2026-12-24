use crate::helpers::*;
use crate::ids::FONT_OF_AGONIES;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Font of Agonies: Whenever you pay life, put that many blood counters on this enchantment.
// {1}{B}, Remove four blood counters from this enchantment: Destroy target creature.
pub fn card() -> CardDefinition {
    let blood = || CounterKind::Named("blood".to_string());
    CardDefinition::enchantment(FONT_OF_AGONIES, "Font of Agonies", "{B}")
        .with_ability(
            Ability::triggered(
                // Rule 119.4: life paid.
                Trigger::On(
                    EventFilter::new(EventKind::LifeLost)
                        .by(Who::You)
                        .with(EventPredicate::LifePaid),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: blood(),
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever you pay life, put that many blood counters on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(cost("{1}{B}")),
                    Cost::RemoveCounters {
                        counter: blood(),
                        count: 4,
                    },
                ],
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{1}{B}, Remove four blood counters from this enchantment: Destroy target creature."),
        )
}
