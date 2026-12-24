use crate::helpers::cost;
use crate::ids::JUBILANT_MASCOT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Jubilant Mascot: At the beginning of combat on your turn, you may pay {3}{W}. If you do, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUBILANT_MASCOT,
        "Jubilant Mascot",
        "{2}{W}",
        &["Homunculus"],
        1,
        1,
    )
    // Rule 701.41a: the targets are chosen as it triggers, the payment made
    // as it resolves.
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            TargetSpec::support(2, true),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::support(2))),
                otherwise: None,
            },
        )
        .with_text(
            "At the beginning of combat on your turn, you may pay {3}{W}. If you do, support 2.",
        ),
    )
}
