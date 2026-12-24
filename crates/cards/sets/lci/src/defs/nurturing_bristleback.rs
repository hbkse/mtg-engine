use crate::helpers::*;
use crate::ids::NURTURING_BRISTLEBACK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nurturing Bristleback: When this creature enters, create a 3/3 green Dinosaur creature token.
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NURTURING_BRISTLEBACK,
        "Nurturing Bristleback",
        "{5}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("lci", token_ids::DINOSAUR_3_3_GREEN),
            1,
        ))
        .with_text("When this creature enters, create a 3/3 green Dinosaur creature token."),
    )
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
