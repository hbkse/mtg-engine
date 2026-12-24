use crate::helpers::*;
use crate::ids::SARULI_CARETAKER;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Saruli Caretaker: Defender
// {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARULI_CARETAKER,
        "Saruli Caretaker",
        "{G}",
        &["Dryad"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::tap_matching(creatures_you_control(), 1)],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
