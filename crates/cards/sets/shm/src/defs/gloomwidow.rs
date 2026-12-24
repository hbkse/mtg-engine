use crate::ids::GLOOMWIDOW;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gloomwidow: Reach
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLOOMWIDOW, "Gloomwidow", "{2}{G}", &["Spider"], 3, 3)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
}
