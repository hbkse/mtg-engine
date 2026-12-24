use crate::ids::OCHRAN_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ochran Assassin: Deathtouch
// All creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OCHRAN_ASSASSIN,
        "Ochran Assassin",
        "{1}{B}{G}",
        &["Elf", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    // Rule 509.1c: a requirement for every creature able to block it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
}
