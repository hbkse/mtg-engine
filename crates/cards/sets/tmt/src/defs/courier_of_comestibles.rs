use crate::helpers::*;
use crate::ids::COURIER_OF_COMESTIBLES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Courier of Comestibles: When this creature enters, you may search your library for a Food card, reveal it, put it into your hand, then shuffle. If you don't put a card into your hand this way, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURIER_OF_COMESTIBLES,
        "Courier of Comestibles",
        "{1}{G}",
        &["Human", "Citizen"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                // Rule 701.23a: searching for up to one Food card (none is
                // "you don't").
                Effect::Optional { effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().subtype("Food"),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                }) }.named("found"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("found"),
                        n: 0,
                    },
                    Effect::create_tokens(token("tmt", token_ids::FOOD), 1),
                ),
            ]),
        )
        .with_text("When this creature enters, you may search your library for a Food card, reveal it, put it into your hand, then shuffle. If you don't put a card into your hand this way, create a Food token."),
    )
}
