use crate::ids::TREETOP_RANGERS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Treetop Rangers: This creature can't be blocked except by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_RANGERS,
        "Treetop Rangers",
        "{2}{G}",
        &["Elf", "Ranger"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        ),
    }))
}
