use crate::helpers::*;
use crate::ids::SOURBREAD_AUNTIE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sourbread Auntie: When this creature enters, you may blight 2. If you do, create two 1/1 black and red Goblin creature tokens. (To blight 2, put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOURBREAD_AUNTIE,
        "Sourbread Auntie",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::may_blight(
            2,
            Effect::create_tokens(token("ecl", token_ids::GOBLIN_1_1_BLACK_RED), 2),
        ))
        .with_text("When this creature enters, you may blight 2. If you do, create two 1/1 black and red Goblin creature tokens."),
    )
}
