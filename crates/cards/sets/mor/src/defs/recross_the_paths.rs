use crate::ids::RECROSS_THE_PATHS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Recross the Paths: Reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield and the rest on the bottom of your library in any order. Clash with an opponent. If you win, return Recross the Paths to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECROSS_THE_PATHS, "Recross the Paths", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                count: None,
                choose: None,
            },
            Effect::clash(),
            // Rule 608.2n: with a won clash the spell goes to its owner's
            // hand as it resolves, never to the graveyard.
            Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
        ]),
    )
}
