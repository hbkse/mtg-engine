use crate::helpers::*;
use crate::ids::FALLAJI_ARCHAEOLOGIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Fallaji Archaeologist: When this creature enters, mill three cards. You may put a noncreature, nonland card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLAJI_ARCHAEOLOGIST,
        "Fallaji Archaeologist",
        "{1}{U}",
        &["Human", "Scout"],
        0,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }.named("milled"),
            // Rules 701.17a, 701.17c: the cards just milled, wherever they went.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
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
        .with_text("When this creature enters, mill three cards. You may put a noncreature, nonland card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature."),
    )
}
