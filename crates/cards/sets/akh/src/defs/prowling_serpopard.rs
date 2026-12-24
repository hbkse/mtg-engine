use crate::ids::PROWLING_SERPOPARD;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Prowling Serpopard: This spell can't be countered.
// Creature spells you control can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_SERPOPARD,
        "Prowling Serpopard",
        "{1}{G}{G}",
        &["Cat", "Snake"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
    )))
}
