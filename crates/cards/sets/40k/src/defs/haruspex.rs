use crate::helpers::*;
use crate::ids::HARUSPEX;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Haruspex: Rapacious Hunger — Whenever another creature dies, put a +1/+1 counter on this creature.
// Devouring Monster — {T}, Remove X +1/+1 counters from this creature: Add X mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARUSPEX, "Haruspex", "{3}{G}", &["Tyranid"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("Rapacious Hunger — Whenever another creature dies, put a +1/+1 counter on this creature."),
        )
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::X,
            }),
        ))
}
