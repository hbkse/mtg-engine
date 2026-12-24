use crate::ids::HOSTILE_NEGOTIATIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};

// Hostile Negotiations: Exile the top three cards of your library in a face-down pile, then exile the top three cards of your library in another face-down pile. Look at the cards in each pile, then turn a pile of your choice face up. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard. You lose 3 life.
pub fn card() -> CardDefinition {
    let top_three = || {
        Effect::ExileFaceDown(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(3)),
        })
    };
    // Rules 406.3 / 700.3: the first pile is tracked, the second is the
    // last moved; neither changes until the opponent's choice moves them.
    let piles = || [Objects::named("exiled"), Objects::named("exiled next")];
    CardDefinition::instant(HOSTILE_NEGOTIATIONS, "Hostile Negotiations", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            top_three().named("exiled"),
            top_three().named("exiled next"),
            Effect::LookAt {
                what: Objects::named("exiled"),
                player: PlayerRef::Controller,
            },
            Effect::LookAt {
                what: Objects::named("exiled next"),
                player: PlayerRef::Controller,
            },
            Effect::ChoosePile {
                piles: piles(),
                chooser: PlayerRef::Controller,
                chosen: CardDestination::FaceUp,
                other: CardDestination::Stay,
                add_to_chosen: false,
            },
            Effect::ChoosePile {
                piles: piles(),
                chooser: PlayerRef::EachOpponent,
                chosen: CardDestination::Hand,
                other: CardDestination::Graveyard,
                add_to_chosen: false,
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
