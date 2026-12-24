use crate::helpers::*;
use crate::ids::KARPLUSAN_HOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karplusan Hound: Whenever this creature attacks, if you control a Chandra planeswalker, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_HOUND,
        "Karplusan Hound",
        "{3}{R}",
        &["Dog"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Chandra")
                    .you_control(),
                1,
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever this creature attacks, if you control a Chandra planeswalker, this creature deals 2 damage to any target."),
    )
}
