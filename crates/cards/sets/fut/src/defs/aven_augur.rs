use crate::ids::AVEN_AUGUR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Aven Augur: Flying
// Sacrifice this creature: Return up to two target creatures to their owners' hands. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_AUGUR,
        "Aven Augur",
        "{3}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
        })
        .with_text("Sacrifice this creature: Return up to two target creatures to their owners' hands. Activate only during your upkeep."),
    )
}
