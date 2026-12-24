use crate::ids::STRATOZEPPELID;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stratozeppelid: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRATOZEPPELID, "Stratozeppelid", "{4}{U}", &["Beast"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            ),
        }))
}
