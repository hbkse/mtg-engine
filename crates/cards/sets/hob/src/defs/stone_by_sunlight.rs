use crate::ids::STONE_BY_SUNLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone by Sunlight: Choose one —
// • Destroy target creature with power 4 or greater.
// • Until end of turn, target creature becomes an artifact in addition to its other types and gains indestructible. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONE_BY_SUNLIGHT, "Stone by Sunlight", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact],
                    add_abilities: vec![Ability::Keyword(Indestructible)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        ),
    ])
}
