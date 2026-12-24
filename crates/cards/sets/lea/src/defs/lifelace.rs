use crate::ids::LIFELACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Lifelace: Target spell or permanent becomes green. (Mana symbols on that permanent remain unchanged.)
pub fn card() -> CardDefinition {
    // No duration (rule 611.2a: it lasts indefinitely); an effect on a
    // spell carries to the permanent it becomes (rule 400.7a).
    CardDefinition::instant(LIFELACE, "Lifelace", "{G}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::Object(ObjectFilter::permanent()),
        ]))],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Green]),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}
