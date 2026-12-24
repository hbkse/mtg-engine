use crate::helpers::*;
use crate::ids::STUBBORN_DENIAL;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stubborn Denial: Counter target noncreature spell unless its controller pays {1}.
// Ferocious — If you control a creature with power 4 or greater, counter that spell instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STUBBORN_DENIAL, "Stubborn Denial", "{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        Effect::if_else(
            ferocious(),
            Effect::counter(0),
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    )
}
