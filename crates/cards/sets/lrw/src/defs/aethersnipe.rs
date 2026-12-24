use crate::helpers::*;
use crate::ids::AETHERSNIPE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aethersnipe: When this creature enters, return target nonland permanent to its owner's hand.
// Evoke {1}{U}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AETHERSNIPE, "Aethersnipe", "{5}{U}", &["Elemental"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text(
                "When this creature enters, return target nonland permanent to its owner's hand.",
            ),
        )
        .evoke("{1}{U}{U}")
}
