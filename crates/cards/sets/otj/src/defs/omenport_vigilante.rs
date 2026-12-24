use crate::helpers::*;
use crate::ids::OMENPORT_VIGILANTE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Omenport Vigilante: This creature has double strike as long as you've committed a crime this turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMENPORT_VIGILANTE,
        "Omenport Vigilante",
        "{1}{W}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    // Rule 700.13.
    .with_ability(self_static(
        committed_crime_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
