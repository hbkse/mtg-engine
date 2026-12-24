use crate::ids::UTVARA_SCALPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Utvara Scalper: Flying
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UTVARA_SCALPER,
        "Utvara Scalper",
        "{1}{R}",
        &["Goblin", "Scout"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
