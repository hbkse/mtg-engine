use crate::helpers::*;
use crate::ids::EMERIA_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Emeria Angel: Flying
// Landfall — Whenever a land you control enters, you may create a 1/1 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMERIA_ANGEL, "Emeria Angel", "{2}{W}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("zen", token_ids::BIRD_1_1_WHITE),
                        1,
                    )),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may create a 1/1 white Bird creature token with flying."),
        )
}
