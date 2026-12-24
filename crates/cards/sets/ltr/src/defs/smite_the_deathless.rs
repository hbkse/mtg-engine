use crate::helpers::*;
use crate::ids::SMITE_THE_DEATHLESS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Smite the Deathless: Smite the Deathless deals 3 damage to target creature. That creature loses indestructible until end of turn. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMITE_THE_DEATHLESS, "Smite the Deathless", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        // Ruling: the rest applies even if no damage is dealt.
        Effect::seq(vec![
            Effect::damage(3, 0),
            // Rule 613.1f: an effect that removes an ability.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Indestructible],
                    ..Default::default()
                }),
            ),
            exile_instead_of_dying(0),
        ]),
    )
}
