use crate::helpers::*;
use crate::ids::ILLUSTRIOUS_HISTORIAN;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Illustrious Historian: {5}, Exile this card from your graveyard: Create a tapped 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSTRIOUS_HISTORIAN,
        "Illustrious Historian",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{5}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1).tokens_tapped(),
            false,
        )
        .with_text("{5}, Exile this card from your graveyard: Create a tapped 3/2 red and white Spirit creature token."),
    )
}
