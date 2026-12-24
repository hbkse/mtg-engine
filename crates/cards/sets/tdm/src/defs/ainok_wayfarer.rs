use crate::helpers::*;
use crate::ids::AINOK_WAYFARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Ainok Wayfarer: When this creature enters, mill three cards. You may put a land card from among them into your hand. If you don't, put a +1/+1 counter on this creature. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AINOK_WAYFARER, "Ainok Wayfarer", "{1}{G}", &["Dog", "Scout"], 1, 1)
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
            .with_text("When this creature enters, mill three cards. You may put a land card from among them into your hand. If you don't, put a +1/+1 counter on this creature."),
        )
}
