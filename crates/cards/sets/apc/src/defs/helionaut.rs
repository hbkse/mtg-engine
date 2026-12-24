use crate::helpers::*;
use crate::ids::HELIONAUT;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Helionaut: Flying
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELIONAUT,
        "Helionaut",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
