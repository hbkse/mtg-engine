use crate::helpers::*;
use crate::ids::DIVERT_DISASTER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Divert Disaster: Counter target spell unless its controller pays {2}. If they do, you create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVERT_DISASTER, "Divert Disaster", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: "unless its controller pays".
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: Some(Box::new(Effect::create_tokens(
                token("eoe", token_ids::LANDER),
                1,
            ))),
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
