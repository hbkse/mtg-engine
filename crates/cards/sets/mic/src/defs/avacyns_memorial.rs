use crate::ids::AVACYNS_MEMORIAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Avacyn's Memorial: Indestructible
// Other legendary permanents you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AVACYNS_MEMORIAL, "Avacyn's Memorial", "{5}{W}{W}{W}")
        .legendary()
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .supertype(Supertype::Legendary)
                .you_control()
                .other(),
            Keyword::Indestructible,
        ))
}
