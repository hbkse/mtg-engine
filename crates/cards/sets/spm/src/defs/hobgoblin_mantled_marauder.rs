use crate::ids::HOBGOBLIN_MANTLED_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Hobgoblin, Mantled Marauder: Flying, haste
// Whenever you discard a card, Hobgoblin gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOBGOBLIN_MANTLED_MARAUDER,
        "Hobgoblin, Mantled Marauder",
        "{1}{R}",
        &["Goblin", "Human", "Villain"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you discard a card, Hobgoblin gets +2/+0 until end of turn."),
    )
}
