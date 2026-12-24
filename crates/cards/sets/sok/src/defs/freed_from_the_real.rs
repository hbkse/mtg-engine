use crate::helpers::*;
use crate::ids::FREED_FROM_THE_REAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Freed from the Real: Enchant creature
// {U}: Tap enchanted creature.
// {U}: Untap enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FREED_FROM_THE_REAL,
        "Freed from the Real",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::Tap(Objects::Attached))
            .with_text("{U}: Tap enchanted creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::Attached))
            .with_text("{U}: Untap enchanted creature."),
    )
}
