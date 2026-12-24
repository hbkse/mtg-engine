use crate::ids::SINISTER_GNARLBARK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sinister Gnarlbark: At the beginning of your end step, draw a card and blight 1. (Put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINISTER_GNARLBARK,
        "Sinister Gnarlbark",
        "{2}{B}",
        &["Treefolk", "Warlock"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::blight(1)]),
        )
        .with_text("At the beginning of your end step, draw a card and blight 1."),
    )
}
