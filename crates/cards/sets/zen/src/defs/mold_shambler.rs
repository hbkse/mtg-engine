use crate::ids::MOLD_SHAMBLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mold Shambler: Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
// When this creature enters, if it was kicked, destroy target noncreature permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLD_SHAMBLER,
        "Mold Shambler",
        "{3}{G}",
        &["Fungus", "Beast"],
        3,
        3,
    )
    .with_ability(Ability::kicker("{1}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, if it was kicked, destroy target noncreature permanent.",
        ),
    )
}
