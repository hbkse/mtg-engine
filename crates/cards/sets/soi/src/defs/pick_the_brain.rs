use crate::helpers::*;
use crate::ids::PICK_THE_BRAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Pick the Brain: Target opponent reveals their hand. You choose a nonland card from it and exile that card.
// Delirium — If there are four or more card types among cards in your graveyard, search that player's graveyard, hand, and library for any number of cards with the same name as the exiled card, exile those cards, then that player shuffles.
pub fn card() -> CardDefinition {
    let the_player = || PlayerRef::Target(0);
    let same_name = || {
        ObjectFilter::in_zone(FilterZone::Any).shares(
            SharedQuality::Name,
            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("exiled")),
        )
    };
    CardDefinition::sorcery(PICK_THE_BRAIN, "Pick the Brain", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(the_player()),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // Rule 701.20a / 400.7: the exiled card, found again by name.
            Effect::exile(Objects::named("taken")).named("exiled"),
            Effect::when(
                delirium(),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(the_player()),
                        CardSource::HandOf(the_player()),
                        CardSource::LibraryOf(the_player()),
                    ]),
                    filter: same_name(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        ]),
    )
}
