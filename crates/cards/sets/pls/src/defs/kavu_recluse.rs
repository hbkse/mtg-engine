use crate::ids::KAVU_RECLUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kavu Recluse: {T}: Target land becomes a Forest until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_RECLUSE, "Kavu Recluse", "{2}{R}", &["Kavu"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rule 305.7: it's a Forest instead of its other land types.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Forest".to_string()]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target land becomes a Forest until end of turn."),
    )
}
