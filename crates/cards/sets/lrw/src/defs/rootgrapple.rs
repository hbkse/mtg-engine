use crate::helpers::*;
use crate::ids::ROOTGRAPPLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rootgrapple: Destroy target noncreature permanent. If you control a Treefolk, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROOTGRAPPLE, "Rootgrapple", "{4}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Treefolk"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 109.2: any Treefolk permanent counts.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Treefolk")),
                    Effect::draw(1),
                ),
            ]),
        )
}
