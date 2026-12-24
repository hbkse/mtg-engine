use crate::helpers::*;
use crate::ids::CADRIC_SOUL_KINDLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::ObjectFilter;

// Cadric, Soul Kindler: The "legend rule" doesn't apply to tokens you control.
// Whenever another nontoken legendary permanent you control enters, you may pay {1}. If you do, create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CADRIC_SOUL_KINDLER,
        "Cadric, Soul Kindler",
        "{2}{R}{W}",
        &["Dwarf", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
        filter: ObjectFilter::permanent().token(true).you_control(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .supertype(Supertype::Legendary)
                    .token(false)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    token_copy(Objects::Triggering, CopyExceptions::default()).named("created"),
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::sacrifice(Objects::named("created")),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever another nontoken legendary permanent you control enters, you may pay {1}. If you do, create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
