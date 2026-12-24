use crate::helpers::create_clue;
use crate::ids::FORECASTING_FORTUNE_TELLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Forecasting Fortune Teller: When this creature enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORECASTING_FORTUNE_TELLER,
        "Forecasting Fortune Teller",
        "{1}{U}",
        &["Human", "Advisor", "Ally"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(create_clue())
            .with_text("When this creature enters, create a Clue token."),
    )
}
