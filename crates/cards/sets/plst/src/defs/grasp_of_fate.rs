use crate::helpers::*;
use crate::ids::GRASP_OF_FATE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grasp of Fate: When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield. (Those permanents return under their owners' control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRASP_OF_FATE, "Grasp of Fate", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).one_per_controller()],
            Effect::Exile {
                what: Objects::EachTarget,
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield. (Those permanents return under their owners' control.)"),
    )
}
