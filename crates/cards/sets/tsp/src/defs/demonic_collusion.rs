use crate::ids::DEMONIC_COLLUSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Demonic Collusion: Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONIC_COLLUSION, "Demonic Collusion", "{3}{B}{B}")
        .with_ability(Ability::buyback_with(vec![Cost::discard_cards(
            ObjectFilter::card_in_hand(),
            2,
            vec![],
        )]))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" finds one if the
                // library has any.
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
}
