use crate::helpers::*;
use crate::ids::ZEDRUU_THE_GREATHEARTED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zedruu the Greathearted: At the beginning of your upkeep, you gain X life and draw X cards, where X is the number of permanents you own that your opponents control.
// {U}{R}{W}: Target opponent gains control of target permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEDRUU_THE_GREATHEARTED, "Zedruu the Greathearted", "{1}{U}{R}{W}", &["Minotaur", "Monk"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2h: X is determined once.
                    Effect::SetX(count(
                        ObjectFilter::permanent().you_own().opponent_controls(),
                    )),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, you gain X life and draw X cards, where X is the number of permanents you own that your opponents control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}{R}{W}")],
                vec![
                    TargetSpec::opponent(),
                    TargetSpec::permanent().you_control(),
                ],
                Effect::GainControl {
                    what: Objects::Target(1),
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            )
            .with_text("{U}{R}{W}: Target opponent gains control of target permanent you control."),
        )
}
