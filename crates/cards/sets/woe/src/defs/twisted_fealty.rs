use crate::helpers::*;
use crate::ids::TWISTED_FEALTY;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Twisted Fealty: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
// Create a Wicked Role token attached to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TWISTED_FEALTY, "Twisted Fealty", "{2}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            create_role(token_ids::WICKED, Objects::Target(1)),
        ]),
    )
}
