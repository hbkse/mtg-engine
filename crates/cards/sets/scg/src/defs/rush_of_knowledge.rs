use crate::helpers::*;
use crate::ids::RUSH_OF_KNOWLEDGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rush of Knowledge: Draw cards equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUSH_OF_KNOWLEDGE, "Rush of Knowledge", "{4}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: greatest_mana_value(),
        },
    )
}
