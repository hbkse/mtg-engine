use crate::ids::KYREN_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kyren Glider: Flying
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KYREN_GLIDER, "Kyren Glider", "{1}{R}", &["Goblin"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
}
