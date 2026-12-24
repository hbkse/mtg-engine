use crate::helpers::*;
use crate::ids::BALANCE_OF_TERROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balance of Terror: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy up to one other target artifact or enchantment.
// II, III — Exile up to one other target permanent you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BALANCE_OF_TERROR, "Balance of Terror", "{2}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(artifact_or_enchantment().other()).optional()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy up to one other target artifact or enchantment."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().you_control().other()).optional(),
                ],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 603.7c: the card exiled is fixed as the delayed
                    // trigger is created.
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("II, III — Exile up to one other target permanent you control. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
