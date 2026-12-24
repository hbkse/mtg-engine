use crate::helpers::*;
use crate::ids::TEFERIS_CURSE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Teferi's Curse: Enchant artifact or creature
// Enchanted permanent has phasing. (It phases in or out before its controller untaps during each of their untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TEFERIS_CURSE,
        "Teferi's Curse",
        "{1}{U}",
        artifact_or_creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Phasing))
}
