use crate::helpers::*;
use crate::ids::WORSHIP;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Worship: If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORSHIP, "Worship", "{3}{W}").with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::creature().you_control()),
        // Rules 614.1a / 120.3a.
        StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::ReducesLifeTotalTo(1),
        },
    ))
}
