use crate::helpers::*;
use crate::ids::ELDRITCH_EVOLUTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eldritch Evolution: As an additional cost to cast this spell, sacrifice a creature.
// Search your library for a creature card with mana value X or less, where X is 2 plus the sacrificed creature's mana value. Put that card onto the battlefield, then shuffle. Exile Eldritch Evolution.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELDRITCH_EVOLUTION, "Eldritch Evolution", "{1}{G}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 701.23: the search of the library.
                Effect::Search {
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::Plus(
                            Box::new(Amount::Aggregate {
                                over: Objects::PaidForCost,
                                what: Aggregate::TotalManaValue,
                            }),
                            2,
                        )),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                    shuffle: true,
                },
                Effect::exile(Objects::This),
            ]),
        )
}
