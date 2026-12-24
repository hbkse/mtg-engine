use crate::ids::URBORG_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Urborg Drake: Flying
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URBORG_DRAKE, "Urborg Drake", "{1}{U}{B}", &["Drake"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
