use crate::helpers::*;
use crate::ids::RING_OF_THREE_WISHES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Ring of Three Wishes: This artifact enters with three wish counters on it.
// {5}, {T}, Remove a wish counter from this artifact: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_THREE_WISHES, "Ring of Three Wishes", "{5}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("wish"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{5}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("wish"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library(),
                    // Rule 701.23d: a search for just "a card" finds one if
                    // the library has any.
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )
            .with_text("{5}, {T}, Remove a wish counter from this artifact: Search your library for a card, put that card into your hand, then shuffle."),
        )
}
