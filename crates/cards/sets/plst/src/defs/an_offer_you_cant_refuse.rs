use crate::helpers::*;
use crate::ids::AN_OFFER_YOU_CANT_REFUSE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// An Offer You Can't Refuse: Counter target noncreature spell. Its controller creates two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AN_OFFER_YOU_CANT_REFUSE, "An Offer You Can't Refuse", "{U}").spell(
        vec![TargetSpec::noncreature_spell()],
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("fdn", token_ids::TREASURE)),
                count: Amount::Fixed(2),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
            Effect::counter(0),
        ]),
    )
}
