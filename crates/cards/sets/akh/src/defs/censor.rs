use crate::helpers::*;
use crate::ids::CENSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Censor: Counter target spell unless its controller pays {1}.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CENSOR, "Censor", "{1}{U}")
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_ability(Ability::cycling("{U}"))
}
