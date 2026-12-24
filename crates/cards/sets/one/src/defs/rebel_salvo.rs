use crate::helpers::*;
use crate::ids::REBEL_SALVO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rebel Salvo: Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
// Rebel Salvo deals 5 damage to target creature or planeswalker. That permanent loses indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBEL_SALVO, "Rebel Salvo", "{2}{R}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Equipment").you_control(),
        ))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::seq(vec![
                Effect::damage(5, 0),
                // Rule 613.1f: an ability-removing effect, after the damage.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Indestructible],
                        ..Default::default()
                    }),
                ),
            ]),
        )
}
