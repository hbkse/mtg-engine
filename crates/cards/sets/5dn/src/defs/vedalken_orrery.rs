use crate::ids::VEDALKEN_ORRERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vedalken Orrery: You may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEDALKEN_ORRERY, "Vedalken Orrery", "{4}").with_ability(
        // Rules 609.4 / 609.4a: an "as though" permission, applied
        // alongside any other.
        Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        }),
    )
}
