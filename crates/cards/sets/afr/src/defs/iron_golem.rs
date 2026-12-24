use crate::ids::IRON_GOLEM;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Iron Golem: Vigilance
// This creature attacks or blocks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_GOLEM, "Iron Golem", "{4}", &["Golem"], 5, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::BlocksIfAble,
        }))
}
