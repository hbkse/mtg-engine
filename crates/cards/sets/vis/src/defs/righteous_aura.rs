use crate::helpers::*;
use crate::ids::RIGHTEOUS_AURA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Righteous Aura: {W}, Pay 2 life: The next time a source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIGHTEOUS_AURA, "Righteous Aura", "{1}{W}")
        .with_ability(Ability::activated(
            vec![mana("{W}"), Cost::PayLife(2)],
            vec![],
            Effect::prevent_next_from_chosen_source(ObjectFilter::in_zone(FilterZone::Any), None),
        )
        .with_text("{W}, Pay 2 life: The next time a source of your choice would deal damage to you this turn, prevent that damage."))
}
