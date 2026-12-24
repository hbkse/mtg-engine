use crate::helpers::*;
use crate::ids::CRASH_LANDING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, DamageTo, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crash Landing: Target creature with flying loses flying until end of turn. Crash Landing deals damage to that creature equal to the number of Forests you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRASH_LANDING, "Crash Landing", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Forest").you_control()),
            },
        ]),
    )
}
