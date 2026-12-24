use crate::helpers::artifact_or_creature;
use crate::ids::CAT_OWL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cat-Owl: Flying
// Whenever this creature attacks, untap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAT_OWL, "Cat-Owl", "{3}{W/U}", &["Cat", "Bird"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(artifact_or_creature())],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("Whenever this creature attacks, untap target artifact or creature."),
        )
}
