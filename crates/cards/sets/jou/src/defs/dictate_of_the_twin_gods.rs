use crate::ids::DICTATE_OF_THE_TWIN_GODS;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dictate of the Twin Gods: Flash
// If a source would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        DICTATE_OF_THE_TWIN_GODS,
        "Dictate of the Twin Gods",
        "{3}{R}{R}",
    )
    .with_keywords(&[Keyword::Flash])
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
