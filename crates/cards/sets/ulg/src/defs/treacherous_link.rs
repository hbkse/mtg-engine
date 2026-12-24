use crate::ids::TREACHEROUS_LINK;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Treacherous Link: Enchant creature
// All damage that would be dealt to enchanted creature is dealt to its controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TREACHEROUS_LINK,
        "Treacherous Link",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    // Rule 614.9: the creature's controller, not this Aura's.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            combat: None,
            to: Some(ObjectFilter::attached()),
            to_player: None,
        },
        instead: Instead::RedirectToItsController,
    }))
}
