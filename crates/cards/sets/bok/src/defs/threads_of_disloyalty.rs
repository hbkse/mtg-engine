use crate::ids::THREADS_OF_DISLOYALTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Threads of Disloyalty: Enchant creature with mana value 2 or less
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        THREADS_OF_DISLOYALTY,
        "Threads of Disloyalty",
        "{1}{U}{U}",
        ObjectFilter::creature().max_mana_value(2),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
