use crate::helpers::*;
use crate::ids::BIRTHING_POD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Birthing Pod: ({G/P} can be paid with either {G} or 2 life.)
// {1}{G/P}, {T}, Sacrifice a creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BIRTHING_POD, "Birthing Pod", "{3}{G/P}").with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}{G/P}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            // Rule 608.2h: the sacrificed creature's mana value as it last
            // existed.
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .mana_value_amount(Amount::Plus(
                        Box::new(Amount::Aggregate {
                            over: Objects::PaidForCost,
                            what: Aggregate::TotalManaValue,
                        }),
                        1,
                    )),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{1}{G/P}, {T}, Sacrifice a creature: Search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery."),
    )
}
