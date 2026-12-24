use crate::helpers::*;
use crate::ids::ANGELIC_ASCENSION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Angelic Ascension: Exile target creature or planeswalker. Its controller creates a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELIC_ASCENSION, "Angelic Ascension", "{1}{W}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("m21", token_ids::ANGEL_4_4_WHITE_FLYING)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
