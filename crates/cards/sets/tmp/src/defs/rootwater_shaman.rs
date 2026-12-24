use crate::ids::ROOTWATER_SHAMAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rootwater Shaman: You may cast Aura spells with enchant creature as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_SHAMAN,
        "Rootwater Shaman",
        "{2}{U}",
        &["Merfolk", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell()
            .subtype("Aura")
            .with_enchant(ObjectFilter::creature()),
    }))
}
