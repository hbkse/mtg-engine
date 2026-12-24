use crate::helpers::*;
use crate::ids::MINE_RAIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mine Raider: Trample
// When this creature enters, if you control another outlaw, create a Treasure token. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws. A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINE_RAIDER,
        "Mine Raider",
        "{2}{R}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(outlaws_you_control().other()),
            vec![],
            Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
        )
        .with_text(
            "When this creature enters, if you control another outlaw, create a Treasure token.",
        ),
    )
}
