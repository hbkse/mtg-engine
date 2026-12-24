use crate::helpers::*;
use crate::ids::SENTRY_BOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Sentry Bot: Flash
// This spell costs {1} less to cast for each creature attacking you.
// When this creature enters, you get {E} for each creature attacking you.
// At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    // Rule 508.1b: attacking you, not a planeswalker you control.
    let attacking_you = || ObjectFilter::creature().attacking_player(ControllerFilter::You);
    CardDefinition::creature(SENTRY_BOT, "Sentry Bot", "{4}{W}", &["Robot"], 2, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(attacking_you()),
            condition: None,
        })
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, count(attacking_you())))
                .with_text("When this creature enters, you get {E} for each creature attacking you."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy { amount: Amount::Fixed(3) },
                    then: Some(Box::new(plus_one_counter(Objects::Matching(creatures_you_control())))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on each creature you control."),
        )
}
