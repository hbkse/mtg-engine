use crate::ids::TERRITORIAL_ALLOSAURUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Territorial Allosaurus: Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
// When this creature enters, if it was kicked, it fights another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_ALLOSAURUS,
        "Territorial Allosaurus",
        "{2}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text(
            "When this creature enters, if it was kicked, it fights another target creature.",
        ),
    )
}
