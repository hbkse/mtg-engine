use crate::helpers::*;
use crate::ids::ENTER_THE_AVATAR_STATE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Enter the Avatar State: Until end of turn, target creature you control becomes an Avatar in addition to its other types and gains flying, first strike, lifelink, and hexproof. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENTER_THE_AVATAR_STATE, "Enter the Avatar State", "{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: strings(&["Avatar"]),
                    add_abilities: vec![
                        Ability::Keyword(Flying),
                        Ability::Keyword(FirstStrike),
                        Ability::Keyword(Lifelink),
                        Ability::Keyword(Hexproof),
                    ],
                    ..Default::default()
                }),
            ),
        )
}
