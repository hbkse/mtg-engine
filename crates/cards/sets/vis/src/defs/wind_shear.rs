use crate::ids::WIND_SHEAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Wind Shear: Attacking creatures with flying get -2/-2 and lose flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIND_SHEAR, "Wind Shear", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::creature()
                        .attacking()
                        .with_keyword(Keyword::Flying),
                ),
                -2,
                -2,
            ),
            Effect::until_end_of_turn(
                Objects::Matching(
                    ObjectFilter::creature()
                        .attacking()
                        .with_keyword(Keyword::Flying),
                ),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        ]),
    )
}
