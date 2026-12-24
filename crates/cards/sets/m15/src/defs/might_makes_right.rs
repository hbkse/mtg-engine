use crate::helpers::*;
use crate::ids::MIGHT_MAKES_RIGHT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Might Makes Right: At the beginning of combat on your turn, if you control each creature on the battlefield with the greatest power, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    // "Each creature with the greatest power is yours": you control a
    // creature and no creature an opponent controls has power at least the
    // greatest among yours (two players).
    let condition = Condition::All(vec![
        you_control_one(creatures_you_control()),
        Condition::Not(Box::new(one_exists(opponents_creature().min_power_amount(
            Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestPower,
            },
        )))),
    ]);
    CardDefinition::enchantment(MIGHT_MAKES_RIGHT, "Might Makes Right", "{5}{R}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            condition,
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you control each creature on the battlefield with the greatest power, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn."),
    )
}
