use crate::helpers::*;
use crate::ids::BLANCHWOOD_PROWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Blanchwood Prowler: When this creature enters, mill three cards. You may put a land card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLANCHWOOD_PROWLER,
        "Blanchwood Prowler",
        "{1}{G}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }.named("milled"),
            // Rule 701.17a: "from among the cards milled this way".
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                })),
                plus_one_counter_on(Objects::This),
            ),
        ]))
        .with_text("When this creature enters, mill three cards. You may put a land card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature."),
    )
}
