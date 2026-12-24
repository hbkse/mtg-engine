use crate::helpers::*;
use crate::ids::SPLITTING_THE_POWERSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Splitting the Powerstone: As an additional cost to cast this spell, sacrifice an artifact.
// Create two tapped Powerstone tokens. If the sacrificed artifact was legendary, draw a card. (The tokens are artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SPLITTING_THE_POWERSTONE,
        "Splitting the Powerstone",
        "{2}{U}",
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    )))
    .spell(
        vec![],
        Effect::seq(vec![
            create_powerstones(2),
            Effect::when(
                Condition::Matches {
                    what: Objects::PaidForCost,
                    filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
