use crate::ids::NIGHTCREEP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Nightcreep: Until end of turn, all creatures become black and all lands become Swamps.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NIGHTCREEP, "Nightcreep", "{B}{B}").spell(
        vec![],
        // Rule 611.2c: the creatures and lands as it resolves.
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Black]),
                    ..Default::default()
                }),
            ),
            // Rule 305.7: a land's land types are replaced by Swamp, and it
            // loses the abilities its rules text gave it (creature types stay).
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land)),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Swamp".into()]),
                    ..Default::default()
                }),
            ),
        ]),
    )
}
