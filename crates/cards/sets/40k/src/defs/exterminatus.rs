use crate::helpers::*;
use crate::ids::EXTERMINATUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Exterminatus: Nonland permanents your opponents control lose indestructible until end of turn.
// Destroy all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTERMINATUS, "Exterminatus", "{5}{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Matching(nonland_permanent().opponent_controls()),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Indestructible],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::Destroy(Objects::Matching(nonland_permanent())),
        ]),
    )
}
