use crate::helpers::*;
use crate::ids::RIOT_CONTROL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Riot Control: You gain 1 life for each creature your opponents control. Prevent all damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIOT_CONTROL, "Riot Control", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(opponents_creature()),
            },
            Effect::prevent_damage_to_players(PlayerRef::Controller),
        ]),
    )
}
