use crate::helpers::*;
use crate::ids::ABSTRUSE_INTERFERENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Abstruse Interference: Devoid (This card has no color.)
// Counter target spell unless its controller pays {1}. You create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABSTRUSE_INTERFERENCE, "Abstruse Interference", "{2}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
                Effect::create_tokens(token("ogw", token_ids::ELDRAZI_SCION), 1),
            ]),
        )
}
