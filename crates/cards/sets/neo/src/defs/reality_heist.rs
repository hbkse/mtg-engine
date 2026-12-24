use crate::ids::REALITY_HEIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Reality Heist: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Look at the top seven cards of your library. You may reveal up to two artifact cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_HEIST, "Reality Heist", "{5}{U}{U}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
}
