use crate::ids::JUMP_SCARE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Jump Scare: Until end of turn, target creature gets +2/+2, gains flying, and becomes a Horror enchantment creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUMP_SCARE, "Jump Scare", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Enchantment, CardType::Creature],
                    add_subtypes: vec!["Horror".to_string()],
                    add_abilities: vec![Ability::Keyword(Flying)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        ]),
    )
}
