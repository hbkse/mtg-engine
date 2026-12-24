use crate::helpers::*;
use crate::ids::ACT_OF_AUTHORITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Act of Authority: When this enchantment enters, you may exile target artifact or enchantment.
// At the beginning of your upkeep, you may exile target artifact or enchantment. If you do, its controller gains control of this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ACT_OF_AUTHORITY, "Act of Authority", "{1}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::Target(0))),
                },
            )
            .with_text("When this enchantment enters, you may exile target artifact or enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            // Rule 608.2h: its controller as it last existed.
                            Effect::GainControl {
                                what: Objects::This,
                                player: PlayerRef::ControllerOfTarget(0),
                                until_end_of_turn: false,
                            },
                        ),
                    ])),
                },
            )
            .with_text("At the beginning of your upkeep, you may exile target artifact or enchantment. If you do, its controller gains control of this enchantment."),
        )
}
