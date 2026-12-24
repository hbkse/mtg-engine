use crate::helpers::*;
use crate::ids::ARMAGEDDON_CLOCK;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Armageddon Clock: At the beginning of your upkeep, put a doom counter on
// this artifact. At the beginning of your draw step, this artifact deals
// damage equal to the number of doom counters on it to each player. {4}:
// Remove a doom counter from this artifact. Any player may activate this
// ability but only during any upkeep step.
pub fn card() -> CardDefinition {
    let doom = || CounterKind::Named("doom".into());
    CardDefinition::artifact(ARMAGEDDON_CLOCK, "Armageddon Clock", "{6}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: doom(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, put a doom counter on this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachPlayer),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(doom()),
                    },
                },
            )
            .with_text("At the beginning of your draw step, this artifact deals damage equal to the number of doom counters on it to each player."),
        )
        .with_ability(
            // Rule 602.1b: any player may activate it, only during an upkeep.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                condition: Some(Condition::DuringStep(Step::Upkeep)),
                ..ActivatedAbility::new(
                    vec![mana("{4}")],
                    vec![],
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: doom(),
                        count: Amount::Fixed(1),
                    },
                )
            })
            .with_text("{4}: Remove a doom counter from this artifact. Any player may activate this ability but only during any upkeep step."),
        )
}
