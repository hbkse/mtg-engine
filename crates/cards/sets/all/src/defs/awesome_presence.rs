use crate::helpers::*;
use crate::ids::AWESOME_PRESENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Awesome Presence: Enchant creature
// Enchanted creature can't be blocked unless defending player pays {3} for each creature they control that's blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AWESOME_PRESENCE,
        "Awesome Presence",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_to_block(ObjectFilter::creature(), cost("{3}"))
            .blocking(ObjectFilter::attached()),
    ))
}
