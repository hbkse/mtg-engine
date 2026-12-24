use crate::helpers::*;
use crate::ids::SELESNYA_CHARM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selesnya Charm: Choose one —
// • Target creature gets +2/+2 and gains trample until end of turn.
// • Exile target creature with power 5 or greater.
// • Create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SELESNYA_CHARM, "Selesnya Charm", "{G}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 2, Keyword::Trample),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::create_tokens(token("rtr", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
        ),
    ])
}
