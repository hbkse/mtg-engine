use crate::helpers::*;
use crate::ids::ANCHOR_TO_REALITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Anchor to Reality: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Search your library for an Equipment or Vehicle card, put that card onto the battlefield, then shuffle. If it has mana value less than the sacrificed permanent's mana value, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCHOR_TO_REALITY, "Anchor to Reality", "{2}{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Equipment")
                        .subtype("Vehicle"),
                    1,
                    CardDestination::Battlefield,
                )
                .named("found"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("found"),
                        filter: ObjectFilter::permanent().max_mana_value_amount(Amount::Plus(
                            Box::new(Amount::Aggregate {
                                over: Objects::PaidForCost,
                                what: Aggregate::TotalManaValue,
                            }),
                            -1,
                        )),
                    },
                    Effect::scry(2),
                ),
            ]),
        )
}
