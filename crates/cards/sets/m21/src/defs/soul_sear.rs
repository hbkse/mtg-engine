use crate::ids::SOUL_SEAR;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Soul Sear: Soul Sear deals 5 damage to target creature or planeswalker. That permanent loses indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_SEAR, "Soul Sear", "{2}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            // Rule 613.1f: an ability-removing effect in layer 6.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Indestructible],
                    ..Default::default()
                }),
            ),
        ]),
    )
}
