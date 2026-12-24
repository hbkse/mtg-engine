use crate::helpers::*;
use crate::ids::DOCTOR_STRANGE_SURGEON;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Doctor Strange, Surgeon: Lifelink
// If you would gain life, you gain twice that much life instead.
// At the beginning of each combat, if you have at least 10 life more than your starting life total, creatures you control get +2/+2 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_STRANGE_SURGEON,
        "Doctor Strange, Surgeon",
        "{4}{W}",
        &["Human", "Doctor", "Hero"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 10,
            },
            vec![],
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ]),
        )
        .with_text("At the beginning of each combat, if you have at least 10 life more than your starting life total, creatures you control get +2/+2 and gain vigilance until end of turn."),
    )
}
