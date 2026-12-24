use crate::ids::MOONLACE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Moonlace: Target spell or permanent becomes colorless.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOONLACE, "Moonlace", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), ObjectFilter::permanent()]),
        )],
        // No duration (611.2a).
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![]),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}
