use crate::ids::OFFER_IMMORTALITY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Offer Immortality: Target creature gains deathtouch and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OFFER_IMMORTALITY, "Offer Immortality", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
