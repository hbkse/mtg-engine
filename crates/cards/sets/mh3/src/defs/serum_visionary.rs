use crate::ids::SERUM_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Serum Visionary: When this creature enters, draw a card, then scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERUM_VISIONARY,
        "Serum Visionary",
        "{2}{U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::draw(1), Effect::scry(2)]))
            .with_text("When this creature enters, draw a card, then scry 2."),
    )
}
