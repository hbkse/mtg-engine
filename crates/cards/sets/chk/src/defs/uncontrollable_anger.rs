use crate::ids::UNCONTROLLABLE_ANGER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Uncontrollable Anger: Flash. Enchant creature.
// Enchanted creature gets +2/+2 and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNCONTROLLABLE_ANGER,
        "Uncontrollable Anger",
        "{2}{R}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
