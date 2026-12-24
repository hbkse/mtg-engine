use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::ARAHBO_ROAR_OF_THE_WORLD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Arahbo, Roar of the World: Eminence — At the beginning of combat on your turn, if Arahbo is in the command zone or on the battlefield, another target Cat you control gets +3/+3 until end of turn.
// Whenever another Cat you control attacks, you may pay {1}{G}{W}. If you do, it gains trample and gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        ARAHBO_ROAR_OF_THE_WORLD,
        "Arahbo, Roar of the World",
        "{3}{G}{W}",
        &["Cat", "Avatar"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::eminence(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(of_type("Cat").you_control().other())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::ModifyPowerToughness {
                    power: 3,
                    toughness: 3,
                },
            ),
        )
        .with_text("Eminence — At the beginning of combat on your turn, if Arahbo is in the command zone or on the battlefield, another target Cat you control gets +3/+3 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(of_type("Cat").you_control().other()),
            vec![],
            may_pay(
                "{1}{G}{W}",
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
                    Effect::Pump {
                        what: Objects::Triggering,
                        power: x(),
                        toughness: x(),
                    },
                ]),
            ),
        )
        .with_text("Whenever another Cat you control attacks, you may pay {1}{G}{W}. If you do, it gains trample and gets +X/+X until end of turn, where X is its power."),
    )
}
