use crate::helpers::*;
use crate::ids::PADISHAH_EMPEROR_SHADDAM_IV;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Padishah Emperor Shaddam IV: When Padishah Emperor Shaddam IV enters, you become the monarch.
// Whenever another nontoken creature dies while you're the monarch, you may pay 1 life. If you do, create a Treasure token.
// At the beginning of your end step, destroy target creature with the greatest power among creatures your opponents control.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().opponent_controls();
    CardDefinition::creature(PADISHAH_EMPEROR_SHADDAM_IV, "Padishah Emperor Shaddam IV", "{5}{B}{B}", &["Human", "Noble"], 2, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When Padishah Emperor Shaddam IV enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::dies(ObjectFilter::creature().other().token(false))),
                    condition: Condition::you_are_the_monarch(),
                },
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life { amount: Amount::Fixed(1) },
                    then: Some(Box::new(Effect::create_tokens(token("snc", token_ids::TREASURE), 1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever another nontoken creature dies while you're the monarch, you may pay 1 life. If you do, create a Treasure token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![TargetSpec::object(theirs().min_power_amount(Amount::Aggregate {
                    over: Objects::Matching(theirs()),
                    what: Aggregate::GreatestPower,
                }))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, destroy target creature with the greatest power among creatures your opponents control."),
        )
}
