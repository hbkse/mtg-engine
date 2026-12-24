use crate::helpers::*;
use crate::ids::BLOODY_BETRAYAL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloody Betrayal: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOODY_BETRAYAL, "Bloody Betrayal", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        ]),
    )
}
