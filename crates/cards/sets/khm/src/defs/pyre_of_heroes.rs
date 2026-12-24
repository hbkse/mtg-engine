use crate::helpers::*;
use crate::ids::PYRE_OF_HEROES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::target::{LastObjects, ObjectFilter, Predicate, SharedQuality};

// Pyre of Heroes: {2}, {T}, Sacrifice a creature: Search your library for a creature card that shares a creature type with the sacrificed creature and has mana value equal to 1 plus that creature's mana value. Put that card onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PYRE_OF_HEROES, "Pyre of Heroes", "{2}")
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                // Rule 608.2h: the sacrificed creature as it last existed.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .shares(
                            SharedQuality::CreatureType,
                            ObjectFilter::permanent()
                                .among(Objects::PaidForCost),
                        )
                        .mana_value_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::PaidForCost,
                                what: Quantity::ManaValue,
                            }),
                            1,
                        )),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                },
            )
            .with_text("{2}, {T}, Sacrifice a creature: Search your library for a creature card that shares a creature type with the sacrificed creature and has mana value equal to 1 plus that creature's mana value. Put that card onto the battlefield, then shuffle. Activate only as a sorcery."),
        )
}
