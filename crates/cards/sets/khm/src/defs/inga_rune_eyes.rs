use crate::ids::INGA_RUNE_EYES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Inga Rune-Eyes: When Inga Rune-Eyes enters, scry 3.
// When Inga Rune-Eyes dies, draw three cards if three or more creatures died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGA_RUNE_EYES,
        "Inga Rune-Eyes",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::scry(3)).with_text("When Inga Rune-Eyes enters, scry 3."),
    )
    .with_ability(
        // Counted as it resolves (the ruling): Inga and every creature that
        // died with it or since count, whoever controlled them.
        Ability::when_dies(Effect::If {
            condition: Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature())),
                n: 3,
            },
            then: Box::new(Effect::draw(3)),
            otherwise: None,
        })
        .with_text(
            "When Inga Rune-Eyes dies, draw three cards if three or more creatures died this turn.",
        ),
    )
}
