use crate::ids::STEAM_AUGURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Steam Augury: Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEAM_AUGURY, "Steam Augury", "{2}{U}{R}").spell(
        vec![],
        Effect::separate_piles(
            CardSource::TopOfLibrary(5),
            PlayerRef::EachOpponent,
            CardDestination::Hand,
            CardDestination::Graveyard,
        ),
    )
}
