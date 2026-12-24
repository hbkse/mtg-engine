use crate::helpers::*;
use crate::ids::CLACKBRIDGE_TROLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Clackbridge Troll: Trample, haste
// When this creature enters, target opponent creates three 0/1 white Goat creature tokens.
// At the beginning of combat on your turn, any opponent may sacrifice a creature of their choice. If a player does, tap this creature, you gain 3 life, and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLACKBRIDGE_TROLL, "Clackbridge Troll", "{3}{B}{B}", &["Troll"], 8, 8)
        .with_keywords(&[Trample, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("eld", token_ids::GOAT),
                    Amount::Fixed(3),
                ),
            )
            .with_text("When this creature enters, target opponent creates three 0/1 white Goat creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::EachOpponent,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::Tap(Objects::This),
                        Effect::gain_life(3),
                        Effect::draw(1),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of combat on your turn, any opponent may sacrifice a creature of their choice. If a player does, tap this creature, you gain 3 life, and you draw a card."),
        )
}
