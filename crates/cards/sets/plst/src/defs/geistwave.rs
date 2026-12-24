use crate::helpers::*;
use crate::ids::GEISTWAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geistwave: Return target nonland permanent to its owner's hand. If you controlled that permanent, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GEISTWAVE, "Geistwave", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        // Judged before it leaves (rule 608.2h: whether you controlled it).
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().you_control(),
                },
                Effect::draw(1),
            ),
            Effect::ReturnToHand(Objects::Target(0)),
        ]),
    )
}
