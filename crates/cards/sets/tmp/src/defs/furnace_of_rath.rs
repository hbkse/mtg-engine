use crate::ids::FURNACE_OF_RATH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Furnace of Rath: If a source would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FURNACE_OF_RATH, "Furnace of Rath", "{1}{R}{R}{R}")
        // Rule 614.1a: a replacement effect doubling any source's damage.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        }))
}
