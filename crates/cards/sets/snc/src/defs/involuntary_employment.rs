use crate::helpers::*;
use crate::ids::INVOLUNTARY_EMPLOYMENT;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Involuntary Employment: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVOLUNTARY_EMPLOYMENT, "Involuntary Employment", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        ]),
    )
}
