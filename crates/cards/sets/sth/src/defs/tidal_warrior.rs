use crate::ids::TIDAL_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidal Warrior: {T}: Target land becomes an Island until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_WARRIOR,
        "Tidal Warrior",
        "{U}",
        &["Merfolk", "Warrior"],
        1,
        1,
    )
    // Rule 305.7: it's an Island instead of its other land types.
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Island".to_string()]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target land becomes an Island until end of turn."),
    )
}
