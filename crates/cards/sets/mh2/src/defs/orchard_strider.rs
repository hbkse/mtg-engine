use crate::helpers::*;
use crate::ids::ORCHARD_STRIDER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Orchard Strider: When this creature enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCHARD_STRIDER,
        "Orchard Strider",
        "{4}{G}{G}",
        &["Treefolk"],
        6,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mh2", token_ids::FOOD), 2))
            .with_text("When this creature enters, create two Food tokens."),
    )
    .with_ability(Ability::typecycling("Basic land", "{1}{G}"))
}
