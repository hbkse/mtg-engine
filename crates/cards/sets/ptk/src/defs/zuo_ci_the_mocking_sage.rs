use crate::ids::ZUO_CI_THE_MOCKING_SAGE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zuo Ci, the Mocking Sage: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Zuo Ci can't be blocked by creatures with horsemanship.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUO_CI_THE_MOCKING_SAGE,
        "Zuo Ci, the Mocking Sage",
        "{1}{G}{G}",
        &["Human", "Advisor"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with_keyword(Keyword::Horsemanship),
        ),
    }))
}
