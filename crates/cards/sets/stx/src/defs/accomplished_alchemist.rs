use crate::helpers::*;
use crate::ids::ACCOMPLISHED_ALCHEMIST;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};

// Accomplished Alchemist: {T}: Add one mana of any color.
// {T}: Add X mana of any one color, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCOMPLISHED_ALCHEMIST,
        "Accomplished Alchemist",
        "{3}{G}",
        &["Elf", "Druid"],
        2,
        5,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::life_gained_this_turn(),
        }),
    ))
}
