use crate::ids::FACT_OR_FICTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Fact or Fiction: Reveal the top five cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FACT_OR_FICTION, "Fact or Fiction", "{3}{U}").spell(
        vec![],
        Effect::ChosenBy {
            chooser: PlayerRef::EachOpponent,
            effect: Box::new(Effect::separate_piles(
                CardSource::TopOfLibrary(5),
                PlayerRef::Controller,
                CardDestination::Hand,
                CardDestination::Graveyard,
            )),
        },
    )
}
