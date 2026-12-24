use crate::helpers::*;
use crate::ids::STENSIA_UPRISING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stensia Uprising: At the beginning of your end step, create a 1/1 red Human creature token. Then if you control exactly thirteen permanents, you may sacrifice this enchantment. When you do, it deals 7 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STENSIA_UPRISING, "Stensia Uprising", "{2}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("vow", token_ids::HUMAN_1_1_RED), 1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::permanent().you_control()),
                        n: 13,
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::attached_self(),
                        },
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::damage(7, 0)),
                        })),
                        otherwise: None,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your end step, create a 1/1 red Human creature token. Then if you control exactly thirteen permanents, you may sacrifice this enchantment. When you do, it deals 7 damage to any target."),
    )
}
