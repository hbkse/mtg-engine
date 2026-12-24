use crate::helpers::*;
use crate::ids::COASTAL_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coastal Drake: Flying
// {1}{U}, {T}: Return target Kavu to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COASTAL_DRAKE, "Coastal Drake", "{2}{U}", &["Drake"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Kavu"),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}{U}, {T}: Return target Kavu to its owner's hand."),
        )
}
