use crate::helpers::*;
use crate::ids::CITY_PIGEON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// City Pigeon: Flying
// When this creature leaves the battlefield, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(CITY_PIGEON, "City Pigeon", "{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::create_tokens(token("spm", token_ids::FOOD), 1),
            )
            .with_text("When this creature leaves the battlefield, create a Food token."),
        )
}
