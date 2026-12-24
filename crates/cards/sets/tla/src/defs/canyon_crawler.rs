use crate::helpers::*;
use crate::ids::CANYON_CRAWLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Canyon Crawler: Deathtouch
// When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANYON_CRAWLER,
        "Canyon Crawler",
        "{4}{B}{B}",
        &["Spider", "Beast"],
        6,
        6,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("tla", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
