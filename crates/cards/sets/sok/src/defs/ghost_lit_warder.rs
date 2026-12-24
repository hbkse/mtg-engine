use crate::helpers::*;
use crate::ids::GHOST_LIT_WARDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Ghost-Lit Warder: {3}{U}, {T}: Counter target spell unless its controller pays {2}.
// Channel — {3}{U}, Discard this card: Counter target spell unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_LIT_WARDER,
        "Ghost-Lit Warder",
        "{1}{U}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}"), Cost::Tap],
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("{3}{U}, {T}: Counter target spell unless its controller pays {2}."),
    )
    .with_ability(channel(
        "{3}{U}",
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{4}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
        "Channel — {3}{U}, Discard this card: Counter target spell unless its controller pays {4}.",
    ))
}
