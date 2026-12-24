use crate::ids::KEEPSAKE_GORGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keepsake Gorgon: Deathtouch
// {5}{B}{B}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)
// When this creature becomes monstrous, destroy target non-Gorgon creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPSAKE_GORGON,
        "Keepsake Gorgon",
        "{3}{B}{B}",
        &["Gorgon"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::monstrosity(1, "{5}{B}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .not_subtype("Gorgon"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature becomes monstrous, destroy target non-Gorgon creature an opponent controls."),
    )
}
