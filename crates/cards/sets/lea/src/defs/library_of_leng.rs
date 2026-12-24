use crate::ids::LIBRARY_OF_LENG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Library of Leng: You have no maximum hand size.
// If an effect causes you to discard a card, discard it, but you may put it on top of your library instead of into your graveyard.
// Rule 701.9c: a card put there this way isn't revealed, so its
// characteristics are undefined to whatever asks about it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIBRARY_OF_LENG, "Library of Leng", "{1}")
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: mtg_engine_core::ability::ProposedEvent::Discarded {
                what: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any),
                by_opponent: false,
            },
            instead: mtg_engine_core::ability::Instead::MayPutOnTopOfLibrary { reveal: false },
        }))
}
