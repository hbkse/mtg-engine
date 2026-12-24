use crate::ids::TAOIST_MYSTIC;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Taoist Mystic: This creature can't be blocked by creatures with horsemanship.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAOIST_MYSTIC,
        "Taoist Mystic",
        "{2}{G}",
        &["Human", "Mystic"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with_keyword(Keyword::Horsemanship),
        ),
    }))
}
