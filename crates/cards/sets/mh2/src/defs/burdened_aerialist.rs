use crate::helpers::token;
use crate::ids::BURDENED_AERIALIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Burdened Aerialist: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever you sacrifice a token, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURDENED_AERIALIST,
        "Burdened Aerialist",
        "{2}{U}",
        &["Human", "Pirate"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mh2", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().token(true)),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Whenever you sacrifice a token, this creature gains flying until end of turn."),
    )
}
