use crate::helpers::*;
use crate::ids::REPURPOSING_BAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Repurposing Bay: {2}, {T}, Sacrifice another artifact: Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REPURPOSING_BAY, "Repurposing Bay", "{2}{U}").with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            // Rule 701.23a: search, put it onto the battlefield, shuffle.
            Effect::Search {
                shuffle: true,
                // Rule 608.2h: the sacrificed artifact's mana value as it
                // last existed.
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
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
        .with_text("{2}, {T}, Sacrifice another artifact: Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put that card onto the battlefield, then shuffle. Activate only as a sorcery."),
    )
}
