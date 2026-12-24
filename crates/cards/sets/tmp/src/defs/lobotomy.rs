use crate::ids::LOBOTOMY;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Lobotomy: Target player reveals their hand, then you choose a card other than a basic land card from it. Search that player's graveyard, hand, and library for all cards with the same name as the chosen card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    // Rule 201.2: the cards with the chosen card's name.
    let same_name = |filter: ObjectFilter| {
        filter.shares(
            SharedQuality::Name,
            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("taken")),
        )
    };
    CardDefinition::sorcery(LOBOTOMY, "Lobotomy", "{2}{U}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(their_hand())),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().except(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic),
                ),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // Rule 701.23b: the graveyard is public, so every copy there is
            // found; a search of the hand and library may fail to find some.
            Effect::exile(Objects::Matching(same_name(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            ))),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::LibraryOf(PlayerRef::Target(0)),
                ]),
                filter: same_name(ObjectFilter::in_zone(FilterZone::Any)),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            // The chosen card is exiled even if the search passed it by
            // (nothing happens if it has left the hand, rule 400.7).
            Effect::exile(Objects::named("taken")),
        ]),
    )
}
