use crate::ids::NIGHT_OF_SOULS_BETRAYAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Night of Souls' Betrayal: All creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        NIGHT_OF_SOULS_BETRAYAL,
        "Night of Souls' Betrayal",
        "{2}{B}{B}",
    )
    .legendary()
    .with_ability(Ability::anthem(ObjectFilter::creature(), -1, -1))
}
