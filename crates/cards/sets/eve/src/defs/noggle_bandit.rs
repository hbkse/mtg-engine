use crate::ids::NOGGLE_BANDIT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Noggle Bandit: This creature can't be blocked except by creatures with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGGLE_BANDIT,
        "Noggle Bandit",
        "{1}{U/R}{U/R}",
        &["Noggle", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().without_keyword(Keyword::Defender),
        ),
    }))
}
