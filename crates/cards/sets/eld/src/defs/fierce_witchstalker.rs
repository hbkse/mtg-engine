use crate::helpers::*;
use crate::ids::FIERCE_WITCHSTALKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fierce Witchstalker: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIERCE_WITCHSTALKER,
        "Fierce Witchstalker",
        "{2}{G}{G}",
        &["Wolf"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("eld", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
}
