use crate::ids::DEATHLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Deathlace: Target spell or permanent becomes black. (Mana symbols on that permanent remain unchanged.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATHLACE, "Deathlace", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::spell(), ObjectFilter::permanent()]),
        )],
        // Rule 611.2a: no duration, so it lasts; a spell keeps it as the
        // permanent it becomes (400.7a).
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}
