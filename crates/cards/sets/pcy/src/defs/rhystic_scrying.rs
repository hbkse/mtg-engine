use crate::helpers::*;
use crate::ids::RHYSTIC_SCRYING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ResolutionCost};

// Rhystic Scrying: Draw three cards. Then if any player pays {2}, discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RHYSTIC_SCRYING, "Rhystic Scrying", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::AnyPlayerMayPay {
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(discard(3))),
                otherwise: None,
            },
        ]),
    )
}
