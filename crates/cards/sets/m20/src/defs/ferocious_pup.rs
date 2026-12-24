use crate::helpers::*;
use crate::ids::FEROCIOUS_PUP;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ferocious Pup: When this creature enters, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEROCIOUS_PUP, "Ferocious Pup", "{2}{G}", &["Wolf"], 0, 1)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("m20", token_ids::WOLF_2_2_GREEN),
                1,
            ))
            .with_text("When this creature enters, create a 2/2 green Wolf creature token."),
        )
}
