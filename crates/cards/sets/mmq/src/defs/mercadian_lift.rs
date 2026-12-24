use crate::helpers::*;
use crate::ids::MERCADIAN_LIFT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mercadian Lift: {1}, {T}: Put a winch counter on this artifact.
// {T}, Remove X winch counters from this artifact: You may put a creature card with mana value X from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let winch = || CounterKind::Named("winch".into());
    CardDefinition::artifact(MERCADIAN_LIFT, "Mercadian Lift", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: winch(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}, {T}: Put a winch counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::RemoveXCounters(winch())],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .mana_value_amount(Amount::X),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{T}, Remove X winch counters from this artifact: You may put a creature card with mana value X from your hand onto the battlefield."),
        )
}
