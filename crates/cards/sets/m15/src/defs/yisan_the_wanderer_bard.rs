use crate::helpers::*;
use crate::ids::YISAN_THE_WANDERER_BARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Yisan, the Wanderer Bard: {2}{G}, {T}, Put a verse counter on Yisan: Search your library for a creature card with mana value equal to the number of verse counters on Yisan, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YISAN_THE_WANDERER_BARD,
        "Yisan, the Wanderer Bard",
        "{2}{G}",
        &["Human", "Rogue", "Bard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                Cost::PutCounter {
                    counter: named("verse"),
                    count: 1,
                },
            ],
            vec![],
            // Rule 608.2h: counted as it resolves (Yisan as it last
            // existed if he's gone).
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("verse")),
                    }),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            },
        )
        .with_text("{2}{G}, {T}, Put a verse counter on Yisan: Search your library for a creature card with mana value equal to the number of verse counters on Yisan, put it onto the battlefield, then shuffle."),
    )
}
