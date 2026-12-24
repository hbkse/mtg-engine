use crate::ids::DESECRATOR_HAG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Desecrator Hag: When this creature enters, return to your hand the creature card in your graveyard with the greatest power. If two or more cards are tied for greatest power, you choose one of them.
pub fn card() -> CardDefinition {
    let creature_cards = || {
        ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Creature)
    };
    CardDefinition::creature(
        DESECRATOR_HAG,
        "Desecrator Hag",
        "{2}{B/G}{B/G}",
        &["Hag"],
        2,
        2,
    )
    .with_ability(
        // No target: chosen as it resolves among the cards tied for the
        // greatest power (rule 608.2d).
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::GraveyardOf(PlayerRef::Controller),
            filter: creature_cards().with(Predicate::PowerAmount {
                min: Some(Box::new(Amount::Aggregate {
                    over: Objects::Matching(creature_cards()),
                    what: Aggregate::GreatestPower,
                })),
                max: None,
            }),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When this creature enters, return to your hand the creature card in your graveyard with the greatest power. If two or more cards are tied for greatest power, you choose one of them."),
    )
}
