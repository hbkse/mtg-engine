use crate::helpers::*;
use crate::ids::PETALMANE_BAKU;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;

// Petalmane Baku: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// {1}, Remove X ki counters from this creature: Add X mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PETALMANE_BAKU,
        "Petalmane Baku",
        "{1}{G}",
        &["Spirit"],
        1,
        2,
    )
    .with_ability(ki_counter())
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::RemoveXCounters(named("ki"))],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::X,
        }),
    ))
}
