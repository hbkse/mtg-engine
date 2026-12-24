use crate::ids::THREATS_UNDETECTED;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, Together};

// Threats Undetected: Search your library for up to four creature cards with different powers and reveal them. An opponent chooses two of those cards. Shuffle the chosen cards into your library and put the rest into your hand.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(THREATS_UNDETECTED, "Threats Undetected", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                max: Amount::Fixed(4),
                together: vec![Together::DifferentPowers],
                destination: CardDestination::Stay,
                shuffle: false,
            }
            .named("found"),
            Effect::Reveal(Objects::named("found")),
            Effect::ChooseObjects {
                chooser: PlayerRef::EachOpponent,
                filter: found(),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::Matching(
                found().with(!Predicate::Is(Objects::named("chosen"))),
            )),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
