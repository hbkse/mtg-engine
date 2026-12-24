use crate::helpers::*;
use crate::ids::THRAN_FORGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thran Forge: {2}: Until end of turn, target nonartifact creature gets +1/+0 and becomes an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_FORGE, "Thran Forge", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{2}: Until end of turn, target nonartifact creature gets +1/+0 and becomes an artifact in addition to its other types."),
    )
}
