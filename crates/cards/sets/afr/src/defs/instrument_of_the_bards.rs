use crate::helpers::*;
use crate::ids::INSTRUMENT_OF_THE_BARDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Instrument of the Bards: At the beginning of your upkeep, you may put a harmony counter on Instrument of the Bards.
// {3}{G}, {T}: Search your library for a creature card with mana value equal to the number of harmony counters on Instrument of the Bards, reveal it, and put it into your hand. If that card is legendary, create a Treasure token. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSTRUMENT_OF_THE_BARDS, "Instrument of the Bards", "{G}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("harmony"), 1)),
                },
            )
            .with_text("At the beginning of your upkeep, you may put a harmony counter on Instrument of the Bards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .mana_value_amount(Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("harmony")),
                            }),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Hand,
                    }.named("found"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("found"),
                            filter: ObjectFilter::card_in_hand().supertype(Supertype::Legendary),
                        },
                        Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
                    ),
                ]),
            )
            .with_text("{3}{G}, {T}: Search your library for a creature card with mana value equal to the number of harmony counters on Instrument of the Bards, reveal it, and put it into your hand. If that card is legendary, create a Treasure token. Then shuffle."),
        )
}
