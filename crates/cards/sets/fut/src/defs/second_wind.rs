use crate::ids::SECOND_WIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Second Wind: Enchant creature
// {T}: Tap enchanted creature.
// {T}: Untap enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SECOND_WIND,
        "Second Wind",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::Tap(Objects::Attached))
            .with_text("{T}: Tap enchanted creature."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::Untap(Objects::Attached))
            .with_text("{T}: Untap enchanted creature."),
    )
}
