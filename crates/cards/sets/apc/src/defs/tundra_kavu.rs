use crate::ids::TUNDRA_KAVU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tundra Kavu: {T}: Target land becomes a Plains or an Island until end of turn.
pub fn card() -> CardDefinition {
    // Rule 305.7: it has that land type instead of its other land types.
    let becomes = |land_type: &str| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_subtypes: Some(vec![land_type.to_string()]),
                ..Default::default()
            }),
        )
    };
    CardDefinition::creature(TUNDRA_KAVU, "Tundra Kavu", "{2}{R}", &["Kavu"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::ChoiceOf(vec![
                becomes("Plains").worded("Plains"),
                becomes("Island").worded("Island"),
            ]),
        )
        .with_text("{T}: Target land becomes a Plains or an Island until end of turn."),
    )
}
