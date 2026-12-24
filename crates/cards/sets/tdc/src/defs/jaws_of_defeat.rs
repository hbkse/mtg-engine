use crate::helpers::*;
use crate::ids::JAWS_OF_DEFEAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Jaws of Defeat: Whenever a creature you control enters, target opponent loses life equal to the difference between that creature's power and its toughness.
pub fn card() -> CardDefinition {
    let its = |what| {
        Box::new(Amount::Quantity {
            of: Objects::Triggering,
            what,
        })
    };
    CardDefinition::enchantment(JAWS_OF_DEFEAT, "Jaws of Defeat", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                // The smaller of the two numbers subtracted from the larger.
                amount: Amount::IfElse {
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(its(Quantity::Power), its(Quantity::Toughness)),
                        n: 0,
                    }),
                    then: Box::new(Amount::Minus(its(Quantity::Power), its(Quantity::Toughness))),
                    otherwise: Box::new(Amount::Minus(
                        its(Quantity::Toughness),
                        its(Quantity::Power),
                    )),
                },
            },
        )
        .with_text("Whenever a creature you control enters, target opponent loses life equal to the difference between that creature's power and its toughness."),
    )
}
