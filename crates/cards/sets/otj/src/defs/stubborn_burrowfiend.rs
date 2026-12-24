use crate::helpers::*;
use crate::ids::STUBBORN_BURROWFIEND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Stubborn Burrowfiend: Whenever this creature becomes saddled for the first time each turn, mill two cards, then this creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUBBORN_BURROWFIEND,
        "Stubborn Burrowfiend",
        "{1}{G}",
        &["Badger", "Beast", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameSaddled)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::Pump {
                    what: Objects::This,
                    power: count(creature_card_in_your_graveyard()),
                    toughness: count(creature_card_in_your_graveyard()),
                },
            ]),
        )
        .with_text("Whenever this creature becomes saddled for the first time each turn, mill two cards, then this creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard."),
    )
    .with_ability(Ability::saddle(2))
}
