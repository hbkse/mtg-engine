use crate::ids::THOUGHTLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Thoughtlace: Target spell or permanent becomes blue. (Mana symbols on that permanent remain unchanged.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHTLACE, "Thoughtlace", "{U}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::Object(ObjectFilter::permanent()),
        ]))],
        // No duration (rule 611.2a: it lasts indefinitely); an effect on a
        // spell carries to the permanent it becomes (rule 400.7a).
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Blue]),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}
