use crate::ids::DISCERNING_TASTE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Discerning Taste: Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard. You gain life equal to the greatest power among creature cards put into your graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISCERNING_TASTE, "Discerning Taste", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            // The rest of the four are the top three cards now (or all that
            // are left of a smaller library).
            Effect::PutIntoGraveyard(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(3)),
            })
            .named("put"),
            // Only those that did reach the graveyard (614.1a), by their
            // power there (208.2a: a "*" counts now).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .among(Objects::named("put")),
                    ),
                    what: Aggregate::GreatestPower,
                },
            },
        ]),
    )
}
