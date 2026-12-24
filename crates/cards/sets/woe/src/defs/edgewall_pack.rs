use crate::helpers::*;
use crate::ids::EDGEWALL_PACK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Edgewall Pack: Menace
// When this creature enters, create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(EDGEWALL_PACK, "Edgewall Pack", "{3}{R}", &["Dog"], 3, 3)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 black Rat creature token with \"This token can't block.\""),
        )
}
