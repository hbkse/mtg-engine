use crate::helpers::*;
use crate::ids::HARDY_OUTLANDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hardy Outlander: Commander creatures you own have "Whenever this creature attacks a player, if no opponent has more life than that player, another target creature you control gets +X/+X until end of turn, where X is this creature's power."
pub fn card() -> CardDefinition {
    let x = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    background(HARDY_OUTLANDER, "Hardy Outlander", "{1}{G}").with_ability(commander_creatures_have(
        Ability::triggered_if(
            // Rule 508.3f: attacking a player, not a planeswalker.
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().attacking_player(ControllerFilter::Any),
                },
            },
            Condition::Not(Box::new(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                    ),
                    n: 1,
                }),
            })),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Whenever this creature attacks a player, if no opponent has more life than that player, another target creature you control gets +X/+X until end of turn, where X is this creature's power."),
    ))
}
