use crate::helpers::*;
use crate::ids::LOFTY_DENIAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lofty Denial: Counter target spell unless its controller pays {1}. If you control a creature with flying, counter that spell unless its controller pays {4} instead.
pub fn card() -> CardDefinition {
    // Rule 118.12: "unless its controller pays".
    let unless_pays = |c: &str| Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost: ResolutionCost::Mana {
            mana: cost(c),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    };
    CardDefinition::instant(LOFTY_DENIAL, "Lofty Denial", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::if_else(
            control_at_least(ObjectFilter::creature().with_keyword(Keyword::Flying), 1),
            unless_pays("{4}"),
            unless_pays("{1}"),
        ),
    )
}
