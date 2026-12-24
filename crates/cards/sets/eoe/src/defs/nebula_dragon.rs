use crate::ids::NEBULA_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nebula Dragon: Flying
// When this creature enters, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEBULA_DRAGON, "Nebula Dragon", "{6}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("When this creature enters, it deals 3 damage to any target."),
        )
}
