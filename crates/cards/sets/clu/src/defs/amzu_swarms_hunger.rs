use crate::helpers::*;
use crate::ids::AMZU_SWARMS_HUNGER;
use crate::token_ids;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Amzu, Swarm's Hunger: Flying, menace
// Other Insects you control have menace.
// Whenever one or more cards leave your graveyard, you may create a 1/1 black and green Insect creature token, then put a number of +1/+1 counters on it equal to the greatest mana value among those cards. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMZU_SWARMS_HUNGER, "Amzu, Swarm's Hunger", "{3}{B}{G}", &["Insect", "Shaman"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Menace])
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Insect").you_control().other(),
            Keyword::Menace,
        ))
        .with_ability(
            // Rule 603.2h: once it has made a token this turn, it doesn't
            // trigger again.
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::create_tokens(token("clu", token_ids::INSECT_1_1_BLACK_GREEN), 1)
                            .named("created"),
                        Effect::PutCounters {
                            on: Objects::named("created"),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Aggregate {
                                over: Objects::Called(Name::GROUP),
                                what: Aggregate::GreatestManaValue,
                            },
                        },
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever one or more cards leave your graveyard, you may create a 1/1 black and green Insect creature token, then put a number of +1/+1 counters on it equal to the greatest mana value among those cards. Do this only once each turn."),
        )
}
