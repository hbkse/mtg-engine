use crate::ids::TALRUUM_PIPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Talruum Piper: All creatures with flying able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALRUUM_PIPER,
        "Talruum Piper",
        "{4}{R}",
        &["Minotaur"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MustBeBlockedByIfAble(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
