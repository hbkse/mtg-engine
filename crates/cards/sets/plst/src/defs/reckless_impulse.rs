use crate::ids::RECKLESS_IMPULSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reckless Impulse: Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_IMPULSE, "Reckless Impulse", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(2)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
