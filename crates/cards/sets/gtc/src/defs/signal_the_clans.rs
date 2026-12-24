use crate::ids::SIGNAL_THE_CLANS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Signal the Clans: Search your library for three creature cards and reveal them. If you reveal three cards with different names, choose one of them at random and put that card into your hand. Shuffle the rest into your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIGNAL_THE_CLANS, "Signal the Clans", "{R}{G}").spell(
        vec![],
        Effect::seq(vec![
            // The three found stay revealed in the library; the search shuffles.
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Creature),
                3,
                CardDestination::Stay,
            )
            .named("found"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::named("found"),
                        what: Aggregate::DistinctNames,
                    },
                    n: 3,
                },
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::named("found"),
                        filter: ObjectFilter::card_in_library().among(Objects::named("found")),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            ),
        ]),
    )
}
