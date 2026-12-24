use crate::ids::IMPETUOUS_DEVILS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Impetuous Devils: Trample, haste
// When this creature attacks, up to one target creature defending player controls blocks it this combat if able.
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPETUOUS_DEVILS,
        "Impetuous Devils",
        "{2}{R}{R}",
        &["Devil"],
        6,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )
                .up_to(Amount::Fixed(1)),
            ],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("When this creature attacks, up to one target creature defending player controls blocks it this combat if able."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
