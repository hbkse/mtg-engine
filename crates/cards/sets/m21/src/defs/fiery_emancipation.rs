use crate::ids::FIERY_EMANCIPATION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fiery Emancipation: If a source you control would deal damage to a permanent or player, it deals triple that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIERY_EMANCIPATION, "Fiery Emancipation", "{3}{R}{R}{R}")
        // Rule 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Triple,
        }))
}
