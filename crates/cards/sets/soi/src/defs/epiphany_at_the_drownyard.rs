use crate::ids::EPIPHANY_AT_THE_DROWNYARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, PlayerRef};

// Epiphany at the Drownyard: Reveal the top X plus one cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        EPIPHANY_AT_THE_DROWNYARD,
        "Epiphany at the Drownyard",
        "{X}{U}",
    )
    .spell(
        vec![],
        Effect::separate_piles(
            CardSource::TopOfLibraryAmount(Amount::Plus(Box::new(Amount::X), 1)),
            PlayerRef::EachOpponent,
            CardDestination::Hand,
            CardDestination::Graveyard,
        ),
    )
}
