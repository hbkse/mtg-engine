use crate::ids::HAUNTING_ECHOES;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Haunting Echoes: Exile all cards from target player's graveyard other than basic land cards. For each card exiled this way, search that player's library for all cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAUNTING_ECHOES, "Haunting Echoes", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .controlled_by_target(0)
                    .except(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic),
                    ),
            ))
            .named("exiled"),
            // Rules 201.2 / 608.2c: every card sharing a name with a card
            // exiled this way. Rule 701.23b: a search for cards with a
            // stated quality may fail to find some of them.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library().shares(
                    SharedQuality::Name,
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                ),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
