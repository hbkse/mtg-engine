use crate::ids::FATHOM_TRAWL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Fathom Trawl: Reveal cards from the top of your library until you reveal three nonland cards. Put the nonland cards revealed this way into your hand, then put the rest of the revealed cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATHOM_TRAWL, "Fathom Trawl", "{3}{U}{U}").spell(
        vec![],
        Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            count: Some(Amount::Fixed(3)),
            choose: None,
        },
    )
}
