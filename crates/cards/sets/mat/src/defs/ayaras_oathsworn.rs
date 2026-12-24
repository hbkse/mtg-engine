use crate::helpers::*;
use crate::ids::AYARAS_OATHSWORN;
use mtg_engine_core::CounterKind;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ayara's Oathsworn: Menace
// Whenever this creature deals combat damage to a player, if it has fewer than four +1/+1 counters on it, put a +1/+1 counter on it. Then if it has exactly four +1/+1 counters on it, search your library for a card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(AYARAS_OATHSWORN, "Ayara's Oathsworn", "{1}{B}", &["Human", "Knight"], 2, 2)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_deals_combat_damage_to_player(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: counters(),
                    n: 4,
                })),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: counters(),
                            n: 4,
                        },
                        Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                    ),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, if it has fewer than four +1/+1 counters on it, put a +1/+1 counter on it. Then if it has exactly four +1/+1 counters on it, search your library for a card, put it into your hand, then shuffle."),
        )
}
