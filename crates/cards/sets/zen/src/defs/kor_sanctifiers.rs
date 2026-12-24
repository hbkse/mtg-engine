use crate::ids::KOR_SANCTIFIERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kor Sanctifiers: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// When this creature enters, if it was kicked, destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_SANCTIFIERS,
        "Kor Sanctifiers",
        "{2}{W}",
        &["Kor", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, if it was kicked, destroy target artifact or enchantment.",
        ),
    )
}
