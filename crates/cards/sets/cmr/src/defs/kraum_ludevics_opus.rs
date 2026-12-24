use crate::ids::KRAUM_LUDEVICS_OPUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kraum, Ludevic's Opus: Flying, haste
// Whenever an opponent casts their second spell each turn, draw a card.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUM_LUDEVICS_OPUS,
        "Kraum, Ludevic's Opus",
        "{3}{U}{R}",
        &["Zombie", "Horror"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 2),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent casts their second spell each turn, draw a card."),
    )
}
