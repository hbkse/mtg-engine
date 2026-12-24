use crate::ids::SCOURGLASS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Scourglass: {T}, Sacrifice this artifact: Destroy all permanents except for artifacts and lands. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCOURGLASS, "Scourglass", "{3}{W}{W}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .not_type(CardType::Artifact)
                        .not_type(CardType::Land),
                )),
            )
        })
        .with_text("{T}, Sacrifice this artifact: Destroy all permanents except for artifacts and lands. Activate only during your upkeep."),
    )
}
