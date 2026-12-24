use crate::ids::TROUBLEMAKER_OUPHE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Troublemaker Ouphe: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// When this creature enters, if it was bargained, exile target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROUBLEMAKER_OUPHE,
        "Troublemaker Ouphe",
        "{1}{G}",
        &["Ouphe"],
        2,
        2,
    )
    .with_ability(Ability::bargain())
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .opponent_controls(),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was bargained, exile target artifact or enchantment an opponent controls."),
    )
}
