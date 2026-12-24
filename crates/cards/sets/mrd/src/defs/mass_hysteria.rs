use crate::ids::MASS_HYSTERIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mass Hysteria: All creatures have haste.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MASS_HYSTERIA, "Mass Hysteria", "{R}")
        .with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Haste))
}
