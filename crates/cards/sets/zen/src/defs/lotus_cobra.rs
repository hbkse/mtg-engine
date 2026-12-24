use crate::helpers::*;
use crate::ids::LOTUS_COBRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Lotus Cobra: Landfall — Whenever a land you control enters, add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOTUS_COBRA, "Lotus Cobra", "{1}{G}", &["Snake"], 2, 1).with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
        .with_text("Landfall — Whenever a land you control enters, add one mana of any color."),
    )
}
