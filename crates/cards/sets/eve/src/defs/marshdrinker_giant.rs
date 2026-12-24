use crate::ids::MARSHDRINKER_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marshdrinker Giant: When this creature enters, destroy target Island or Swamp an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSHDRINKER_GIANT,
        "Marshdrinker Giant",
        "{3}{G}{G}",
        &["Giant", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Island")
                    .subtype("Swamp")
                    .opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, destroy target Island or Swamp an opponent controls.",
        ),
    )
}
