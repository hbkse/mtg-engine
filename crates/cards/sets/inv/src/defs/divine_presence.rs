use crate::ids::DIVINE_PRESENCE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Divine Presence: If a source would deal 4 or more damage to a permanent or player, that source deals 3 damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIVINE_PRESENCE, "Divine Presence", "{2}{W}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
            instead: Instead::LowerTo(Amount::Fixed(3)),
        }),
    )
}
