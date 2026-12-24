use crate::helpers::*;
use crate::ids::MISCALCULATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Miscalculation: Counter target spell unless its controller pays {2}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISCALCULATION, "Miscalculation", "{1}{U}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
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
}
