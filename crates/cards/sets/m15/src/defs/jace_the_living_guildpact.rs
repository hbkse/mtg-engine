use crate::helpers::*;
use crate::ids::JACE_THE_LIVING_GUILDPACT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Jace, the Living Guildpact: +1: Look at the top two cards of your library. Put one of them into your graveyard.
// −3: Return another target nonland permanent to its owner's hand.
// −8: Each player shuffles their hand and graveyard into their library. You draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_THE_LIVING_GUILDPACT,
        "Jace, the Living Guildpact",
        "{2}{U}{U}",
        "Jace",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 401.5: the other card stays on top.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top two cards of your library. Put one of them into your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent().other())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−3: Return another target nonland permanent to its owner's hand."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                            vec![
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                                ObjectFilter::card_in_graveyard()
                                    .owned_by(ControllerFilter::ThatPlayer),
                            ],
                        )),
                        position: LibraryPosition::Shuffled,
                    }),
                },
                Effect::draw(7),
            ]),
        )
        .with_text("−8: Each player shuffles their hand and graveyard into their library. You draw seven cards."),
    )
}
