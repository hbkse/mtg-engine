use crate::helpers::*;
use crate::ids::HUMAN_TORCH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Human Torch: At the beginning of combat on your turn, if you've cast a noncreature spell this turn, Human Torch gains flying, double strike, and haste until end of turn.
// Whenever Human Torch attacks, you may pay {R}{G}{W}{U}. If you do, until end of turn, whenever he deals combat damage to an opponent, he deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUMAN_TORCH, "Human Torch", "{3}{R}", &["Human", "Hero"], 3, 2)
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, Human Torch gains flying, double strike, and haste until end of turn."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{R}{G}{W}{U}"),
                life: 0,
            },
            // Rule 603.7b: a delayed trigger with a stated duration.
            then: Some(Box::new(Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ))),
                // "Each other opponent": there is none in a two-player game
                // (rule 102.2).
                Effect::seq(vec![]),
            ))),
            otherwise: None,
        })
        .with_text("Whenever Human Torch attacks, you may pay {R}{G}{W}{U}. If you do, until end of turn, whenever he deals combat damage to an opponent, he deals that much damage to each other opponent."),
    )
}
