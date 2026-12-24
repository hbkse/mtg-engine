use crate::helpers::*;
use crate::ids::CHITTERING_DISPATCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chittering Dispatcher: Devoid (This card has no color.)
// Myriad
// When this creature leaves the battlefield, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITTERING_DISPATCHER,
        "Chittering Dispatcher",
        "{2}{G}",
        &["Eldrazi", "Drone"],
        2,
        3,
    )
    .devoid()
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 1),
        )
        .with_text("When this creature leaves the battlefield, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
    )
}
