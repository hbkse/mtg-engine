use crate::helpers::*;
use crate::ids::DESCULPTING_BLAST;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Desculpting Blast: Return target nonland permanent to its owner's hand. If it was attacking, create a 1/1 colorless Drone artifact creature token with flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    let bounce = Effect::ReturnToHand(Objects::Target(0));
    // "If it was attacking" is judged before it leaves (it's a new object
    // in the hand, rule 400.7).
    CardDefinition::instant(DESCULPTING_BLAST, "Desculpting Blast", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().attacking(),
            },
            Effect::seq(vec![
                bounce.clone(),
                Effect::create_tokens(token("eoe", token_ids::DRONE_1_1_COLORLESS), 1),
            ]),
            bounce,
        ),
    )
}
