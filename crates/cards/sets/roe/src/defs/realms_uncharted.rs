use crate::ids::REALMS_UNCHARTED;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Realms Uncharted: Search your library for up to four land cards with different names and reveal them. An opponent chooses two of those cards. Put the chosen cards into your graveyard and the rest into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::instant(REALMS_UNCHARTED, "Realms Uncharted", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: false,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                max: Amount::Fixed(4),
                together: vec![Together::DifferentNames],
                destination: CardDestination::Stay,
            }
            .named("found"),
            Effect::Reveal(Objects::Matching(found())),
            // Rule 102.2: in a two-player game, "an opponent" is the other
            // player.
            Effect::choose_objects(PlayerRef::EachOpponent, found(), 2).named("chosen"),
            Effect::PutIntoGraveyard(Objects::named("chosen")),
            Effect::ReturnToHand(Objects::Matching(found())),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
