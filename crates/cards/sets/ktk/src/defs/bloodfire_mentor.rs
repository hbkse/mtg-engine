use crate::helpers::*;
use crate::ids::BLOODFIRE_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bloodfire Mentor: {2}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFIRE_MENTOR,
        "Bloodfire Mentor",
        "{2}{R}",
        &["Efreet", "Shaman"],
        0,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![], loot())
            .with_text("{2}{U}, {T}: Draw a card, then discard a card."),
    )
}
