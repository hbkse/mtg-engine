use crate::helpers::*;
use crate::ids::DANCE_WITH_CALAMITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dance with Calamity: Shuffle your library. As many times as you choose, you may exile the top card of your library. If the total mana value of the cards exiled this way is 13 or less, you may cast any number of spells from among those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DANCE_WITH_CALAMITY, "Dance with Calamity", "{7}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            // "As many times as you choose": none, too.
            may(Effect::may_repeat(
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .joining("exiled"),
            )),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::named("exiled"),
                        what: Aggregate::TotalManaValue,
                    },
                    n: 14,
                })),
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                    true,
                ),
            ),
        ]),
    )
}
