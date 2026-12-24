use crate::ids::MANDROID_SQUADRON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Mandroid Squadron: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANDROID_SQUADRON,
        "Mandroid Squadron",
        "{1}{W}",
        &["Human", "Soldier"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
