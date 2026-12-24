use crate::helpers::*;
use crate::ids::ICERIDGE_SERPENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Iceridge Serpent: When this creature enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICERIDGE_SERPENT, "Iceridge Serpent", "{4}{U}", &["Serpent"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, return target creature an opponent controls to its owner's hand."),
        )
}
