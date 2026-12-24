use crate::ids::CRYSTALLINE_GIANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Crystalline Giant: At the beginning of combat on your turn, choose a kind of counter at random that this creature doesn't have on it from among flying, first strike, deathtouch, hexproof, lifelink, menace, reach, trample, vigilance, and +1/+1. Put a counter of that kind on this creature.
pub fn card() -> CardDefinition {
    let kinds: Vec<CounterKind> = [
        "flying",
        "first strike",
        "deathtouch",
        "hexproof",
        "lifelink",
        "menace",
        "reach",
        "trample",
        "vigilance",
    ]
    .iter()
    .map(|k| CounterKind::Named(k.to_string()))
    .chain(std::iter::once(CounterKind::PlusOnePlusOne))
    .collect();
    // Rule 608.2d: at random, among the kinds it doesn't have.
    let options = kinds
        .into_iter()
        .map(|k| {
            (
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counter(k.clone()),
                })),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: k,
                    count: Amount::Fixed(1),
                },
            )
        })
        .collect();
    CardDefinition::creature(CRYSTALLINE_GIANT, "Crystalline Giant", "{3}", &["Giant"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::AtRandom(options),
            )
            .with_text("At the beginning of combat on your turn, choose a kind of counter at random that this creature doesn't have on it from among flying, first strike, deathtouch, hexproof, lifelink, menace, reach, trample, vigilance, and +1/+1. Put a counter of that kind on this creature."),
        )
}
