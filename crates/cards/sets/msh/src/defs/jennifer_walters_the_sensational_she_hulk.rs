use crate::helpers::*;
use crate::ids::JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jennifer Walters: Your opponents can't cast spells during your turn.
// {3}{G}{W}{W}: Transform Jennifer Walters. Activate only as a sorcery.
// // The Sensational She-Hulk: Reach, trample
// Your opponents can't cast spells during your turn.
// Whenever a creature you control is dealt damage, you may have The Sensational She-Hulk deal that much damage to any target. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
        "Jennifer Walters",
        "{1}{W}",
        &["Human", "Advisor", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(opponents_cant_cast_during_your_turn())
    .with_ability(transform_ability(
        "{3}{G}{W}{W}",
        "{3}{G}{W}{W}: Transform Jennifer Walters. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            JENNIFER_WALTERS_THE_SENSATIONAL_SHE_HULK,
            "The Sensational She-Hulk",
            "{3}{G}{W}{W}",
            &["Gamma", "Hero"],
            6,
            6,
        )
        .legendary()
        .with_keywords(&[Reach, Trample])
        .with_ability(opponents_cant_cast_during_your_turn())
        .with_ability(
            // Rule 603.2h: once it has dealt the damage this turn, it
            // doesn't trigger again.
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::creature().you_control()),
                vec![TargetSpec::any_target()],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::DealDamage {
                            from: Objects::This,
                            to: mtg_engine_core::effect::DamageTo::Target(0),
                            amount: Amount::EventAmount,
                        },
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever a creature you control is dealt damage, you may have The Sensational She-Hulk deal that much damage to any target. Do this only once each turn."),
        ),
    )
}

/// "Your opponents can't cast spells during your turn."
fn opponents_cant_cast_during_your_turn() -> Ability {
    Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    )
}
