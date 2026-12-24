use crate::ids::MURAGANDA_PETROGLYPHS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Muraganda Petroglyphs: Creatures with no abilities get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MURAGANDA_PETROGLYPHS, "Muraganda Petroglyphs", "{3}{G}")
        .with_ability(Ability::anthem(
            ObjectFilter::creature().with_no_abilities(),
            2,
            2,
        ))
}
