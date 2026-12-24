use crate::helpers::*;
use crate::ids::RHYSTIC_CIRCLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rhystic Circle: {1}: Any player may pay {1}. If no one does, the next time a source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RHYSTIC_CIRCLE, "Rhystic Circle", "{2}{W}{W}").with_ability(
    Ability::activated(vec![mana("{1}")], vec![],
        unless_any_player_pays(cost("{1}"),
            Effect::prevent_next_from_chosen_source(ObjectFilter::in_zone(FilterZone::Any), None)))
    .with_text("{1}: Any player may pay {1}. If no one does, the next time a source of your choice would deal damage to you this turn, prevent that damage."))
}
