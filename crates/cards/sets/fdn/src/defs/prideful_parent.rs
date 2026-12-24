use crate::helpers::*;
use crate::ids::PRIDEFUL_PARENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prideful Parent: Vigilance. When this creature enters, create a 1/1 white Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIDEFUL_PARENT, "Prideful Parent", "{2}{W}", &["Cat"], 2, 2)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("fdn", token_ids::CAT_1_1_WHITE),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 white Cat creature token."),
        )
}
