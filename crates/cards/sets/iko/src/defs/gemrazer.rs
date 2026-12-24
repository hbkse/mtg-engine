use crate::helpers::*;
use crate::ids::GEMRAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gemrazer: Mutate {1}{G}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Reach, trample
// Whenever this creature mutates, destroy target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEMRAZER, "Gemrazer", "{3}{G}", &["Beast"], 4, 4)
        .mutate("{1}{G}{G}")
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_mutates(),
                vec![TargetSpec::object(
                    artifact_or_enchantment().opponent_controls(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever this creature mutates, destroy target artifact or enchantment an opponent controls."),
        )
}
