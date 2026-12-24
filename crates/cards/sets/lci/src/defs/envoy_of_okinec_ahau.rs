use crate::helpers::*;
use crate::ids::ENVOY_OF_OKINEC_AHAU;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Envoy of Okinec Ahau: {4}{W}: Create a 1/1 colorless Gnome artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENVOY_OF_OKINEC_AHAU,
        "Envoy of Okinec Ahau",
        "{2}{W}",
        &["Cat", "Advisor"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![],
            Effect::create_tokens(token("lci", token_ids::GNOME), 1),
        )
        .with_text("{4}{W}: Create a 1/1 colorless Gnome artifact creature token."),
    )
}
