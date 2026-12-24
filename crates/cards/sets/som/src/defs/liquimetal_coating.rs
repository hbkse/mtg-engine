use crate::ids::LIQUIMETAL_COATING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Liquimetal Coating: {T}: Target permanent becomes an artifact in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIQUIMETAL_COATING, "Liquimetal Coating", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{T}: Target permanent becomes an artifact in addition to its other types until end of turn."),
    )
}
