use crate::ids::DESERT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Desert: {T}: Add {C}.
// {T}: This land deals 1 damage to target attacking creature. Activate only during the end of combat step.
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT, "Desert")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::DuringStep(Step::EndOfCombat)),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::damage(1, 0),
                )
            })
            .with_text("{T}: This land deals 1 damage to target attacking creature. Activate only during the end of combat step."),
        )
}
