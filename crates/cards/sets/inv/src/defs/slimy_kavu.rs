use crate::ids::SLIMY_KAVU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slimy Kavu: {T}: Target land becomes a Swamp until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLIMY_KAVU, "Slimy Kavu", "{2}{R}", &["Kavu"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rule 305.7: it's a Swamp instead of its other land types.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Swamp".to_string()]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target land becomes a Swamp until end of turn."),
    )
}
