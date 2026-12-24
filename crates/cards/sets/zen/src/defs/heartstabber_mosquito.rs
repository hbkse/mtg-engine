use crate::ids::HEARTSTABBER_MOSQUITO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heartstabber Mosquito: Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTSTABBER_MOSQUITO,
        "Heartstabber Mosquito",
        "{3}{B}",
        &["Insect"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{2}{B}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, destroy target creature."),
    )
}
