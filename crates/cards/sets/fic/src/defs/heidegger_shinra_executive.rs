use crate::helpers::*;
use crate::ids::HEIDEGGER_SHINRA_EXECUTIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Heidegger, Shinra Executive: At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is the number of Soldiers you control.
// At the beginning of your end step, create a number of 1/1 white Soldier creature tokens equal to the number of opponents who control more creatures than you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIDEGGER_SHINRA_EXECUTIVE,
        "Heidegger, Shinra Executive",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(ObjectFilter::permanent().subtype("Soldier").you_control()),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is the number of Soldiers you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("fic", token_ids::SOLDIER_1_1_WHITE),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                            Box::new(count(creatures_you_control())),
                        ),
                        n: 1,
                    }),
                },
            ),
        )
        .with_text("At the beginning of your end step, create a number of 1/1 white Soldier creature tokens equal to the number of opponents who control more creatures than you."),
    )
}
