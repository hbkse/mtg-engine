use crate::ids::SAURONS_RANSOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Sauron's Ransom: Choose an opponent. They look at the top four cards of your library and separate them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAURONS_RANSOM, "Sauron's Ransom", "{1}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(
                    Effect::separate_piles(
                        CardSource::TopOfLibrary(4),
                        PlayerRef::Controller,
                        CardDestination::Hand,
                        CardDestination::Graveyard,
                    )
                    .face_down_pile(),
                ),
            },
            Effect::ring_tempts_you(),
        ]),
    )
}
