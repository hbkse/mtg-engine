use crate::ids::ELITE_GUARDMAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elite Guardmage: Flying
// When this creature enters, you gain 3 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_GUARDMAGE,
        "Elite Guardmage",
        "{2}{W}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]))
            .with_text("When this creature enters, you gain 3 life and draw a card."),
    )
}
