use crate::helpers::*;
use crate::ids::ROOTRIDER_FAUN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Rootrider Faun: {T}: Add {G}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTRIDER_FAUN,
        "Rootrider Faun",
        "{1}{G}",
        &["Satyr", "Scout"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
