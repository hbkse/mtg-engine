use crate::helpers::*;
use crate::ids::JAR_OF_EYEBALLS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Jar of Eyeballs: Whenever a creature you control dies, put two eyeball counters on this artifact.
// {3}, {T}, Remove all eyeball counters from this artifact: Look at the top X cards of your library, where X is the number of eyeball counters removed this way. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JAR_OF_EYEBALLS, "Jar of Eyeballs", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("eyeball"),
                    count: Amount::Fixed(2),
                },
            )
            .with_text("Whenever a creature you control dies, put two eyeball counters on this artifact."),
        )
        // Rules 122.1 / 107.3c: "all" is fixed as it's activated, before
        // the costs are paid: X is the number removed.
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::RemoveXCounters(named("eyeball"))],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_x_is(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("eyeball")),
            })
            .with_text("{3}, {T}, Remove all eyeball counters from this artifact: Look at the top X cards of your library, where X is the number of eyeball counters removed this way. Put one of them into your hand and the rest on the bottom of your library in any order."),
        )
}
