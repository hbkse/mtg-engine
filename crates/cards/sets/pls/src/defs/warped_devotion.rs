use crate::helpers::*;
use crate::ids::WARPED_DEVOTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Warped Devotion: Whenever a permanent is returned to a player's hand, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARPED_DEVOTION, "Warped Devotion", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand)
                    .object(ObjectFilter::permanent()),
            ),
            vec![],
            // Rule 400.3: a card goes to its owner's hand.
            discard_for(1, PlayerRef::OwnerOf(That::Triggering)),
        )
        .with_text(
            "Whenever a permanent is returned to a player's hand, that player discards a card.",
        ),
    )
}
