use crate::helpers::*;
use crate::ids::SCHOLAR_OF_NEW_HORIZONS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Scholar of New Horizons: This creature enters with a +1/+1 counter on it.
// {T}, Remove a counter from a permanent you control: Search your library for a Plains card and reveal it. If an opponent controls more lands than you, you may put that card onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let opponent_controls_more_lands = Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(lands().controlled_by_that_player())),
                Box::new(count(lands().you_control())),
            ),
            n: 1,
        }),
    };
    let found_one = Condition::AmountAtLeast {
        amount: Amount::named("found"),
        n: 1,
    };
    CardDefinition::creature(SCHOLAR_OF_NEW_HORIZONS, "Scholar of New Horizons", "{1}{W}", &["Human", "Scout"], 1, 1)
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
    filter: ObjectFilter::attached_self(),
    counter: CounterKind::PlusOnePlusOne,
    count: Amount::Fixed(1),
    condition: None,
}))
.with_ability(Ability::activated(
    vec![Cost::Tap, Cost::remove_counters_from(ObjectFilter::permanent().you_control(), None, 1)],
    vec![],
    Effect::seq(vec![
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: ObjectFilter::card_in_library().subtype("Plains"),
            min: 0,
            max: 1,
            destination: CardDestination::Stay,
            rest: RestDestination::Stay,
            together: vec![],
        }.named("found"),
        Effect::Reveal(Objects::named("found")),
        Effect::when(
            Condition::All(vec![found_one, opponent_controls_more_lands]),
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
    what: Objects::named("found"),
    owner_controls: false,
    under: None,
    attached_to: None,
    tapped: true,
    counters: vec![],
}.named("put")),
            },
        ),
        Effect::when(
            Condition::AmountEquals { amount: Amount::named("put"), n: 0 },
            Effect::ReturnToHand(Objects::named("found")),
        ),
        Effect::Shuffle { player: PlayerRef::Controller },
    ]),
).with_text("{T}, Remove a counter from a permanent you control: Search your library for a Plains card and reveal it. If an opponent controls more lands than you, you may put that card onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand. Then shuffle."))
}
