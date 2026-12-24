use crate::helpers::*;
use crate::ids::GLUTTONOUS_GUEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Gluttonous Guest: When this creature enters, create a Blood token.
// Whenever you sacrifice a Blood token, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_GUEST,
        "Gluttonous Guest",
        "{2}{B}",
        &["Vampire"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(create_blood(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Blood token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(blood_tokens_you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you sacrifice a Blood token, you gain 1 life."),
    )
}
