use crate::ids::VERTIGO;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vertigo: Vertigo deals 2 damage to target creature with flying. That creature loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VERTIGO, "Vertigo", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Flying),
        )],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // Rule 613.1f: an ability-removing effect.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Flying],
                    ..Default::default()
                }),
            ),
        ]),
    )
}
