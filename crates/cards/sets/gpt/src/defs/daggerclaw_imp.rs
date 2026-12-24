use crate::ids::DAGGERCLAW_IMP;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Daggerclaw Imp: Flying
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAGGERCLAW_IMP, "Daggerclaw Imp", "{2}{B}", &["Imp"], 3, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
}
