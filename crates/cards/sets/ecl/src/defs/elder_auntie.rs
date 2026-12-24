use crate::helpers::*;
use crate::ids::ELDER_AUNTIE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elder Auntie: When this creature enters, create a 1/1 black and red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDER_AUNTIE,
        "Elder Auntie",
        "{2}{R}",
        &["Goblin", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ecl", token_ids::GOBLIN_1_1_BLACK_RED),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 black and red Goblin creature token."),
    )
}
