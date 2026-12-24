use crate::ids::CHAOSLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Chaoslace: Target spell or permanent becomes red. (Its mana symbols remain unchanged.)
pub fn card() -> CardDefinition {
    // No duration (rule 611.2a: it lasts indefinitely); an effect on a
    // spell carries to the permanent it becomes (rule 400.7a).
    CardDefinition::instant(CHAOSLACE, "Chaoslace", "{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::Object(ObjectFilter::permanent()),
        ]))],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_colors: Some(vec![Color::Red]),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}
