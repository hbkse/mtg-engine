use crate::ids::AVACYN_ANGEL_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Avacyn, Angel of Hope: Flying, vigilance, indestructible
// Other permanents you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYN_ANGEL_OF_HOPE,
        "Avacyn, Angel of Hope",
        "{5}{W}{W}{W}",
        &["Angel"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Indestructible])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().other(),
        Keyword::Indestructible,
    ))
}
