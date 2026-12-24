use crate::helpers::*;
use crate::ids::CRYSTALLINE_CRAWLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;

// Crystalline Crawler: Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
// Remove a +1/+1 counter from this creature: Add one mana of any color.
// {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTALLINE_CRAWLER,
        "Crystalline Crawler",
        "{4}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(converge_counters())
    .with_ability(Ability::mana_ability(
        vec![Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 1,
        }],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], plus_one_counter_on(Objects::This))
            .with_text("{T}: Put a +1/+1 counter on this creature."),
    )
}
