use crate::ids::GUIDING_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Guiding Spirit: Flying
// {T}: If the top card of target player's graveyard is a creature card, put that card on top of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUIDING_SPIRIT,
        "Guiding Spirit",
        "{1}{W}{U}",
        &["Angel", "Spirit"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::TargetPlayer(0))
                        .with_type(CardType::Creature)
                        .top_of_graveyard_among(ObjectFilter::card_in_graveyard()),
                ),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{T}: If the top card of target player's graveyard is a creature card, put that card on top of that player's library."),
    )
}
