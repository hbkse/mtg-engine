use crate::helpers::*;
use crate::ids::PHANTOM_INTERFERENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Phantom Interference: Spree (Choose one or more additional costs.)
// + {3} — Create a 2/2 white Spirit creature token with flying.
// + {1} — Counter target spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PHANTOM_INTERFERENCE, "Phantom Interference", "{U}").spree(vec![
        (
            "{3}",
            vec![],
            Effect::create_tokens(token("otj", token_ids::SPIRIT_2_2_WHITE_FLYING), 1),
        ),
        (
            "{1}",
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    ])
}
