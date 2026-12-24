use crate::helpers::*;
use crate::ids::WALKING_BULWARK;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Defender, Haste},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Walking Bulwark: Defender
// {2}: Until end of turn, target creature with defender gains haste, can attack as though it didn't have defender, and assigns combat damage equal to its toughness rather than its power. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_BULWARK,
        "Walking Bulwark",
        "{1}",
        &["Golem"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Defender),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Haste),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::AssignCombatDamageByToughness {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            ]),
        )
        .with_text("{2}: Until end of turn, target creature with defender gains haste, can attack as though it didn't have defender, and assigns combat damage equal to its toughness rather than its power. Activate only as a sorcery."),
    )
}
