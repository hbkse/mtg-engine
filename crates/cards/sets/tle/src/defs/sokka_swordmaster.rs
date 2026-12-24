use crate::ids::SOKKA_SWORDMASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Sokka, Swordmaster: Vigilance
// Equipment spells you cast cost {1} less to cast for each Ally you control.
// At the beginning of combat on your turn, attach up to one target Equipment you control to Sokka.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKKA_SWORDMASTER,
        "Sokka, Swordmaster",
        "{2}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Equipment"),
        amount: 1,
        per: Some(ObjectFilter::permanent().subtype("Ally").you_control()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                    .optional(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::This,
            },
        )
        .with_text("At the beginning of combat on your turn, attach up to one target Equipment you control to Sokka."),
    )
}
