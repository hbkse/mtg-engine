use crate::helpers::*;
use crate::ids::BONDED_FETCH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bonded Fetch: Defender, haste
// {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONDED_FETCH,
        "Bonded Fetch",
        "{2}{U}",
        &["Homunculus"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Haste])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
}
