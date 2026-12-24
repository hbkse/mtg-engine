use crate::ids::RENOUNCE_THE_GUILDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Renounce the Guilds: Each player sacrifices a multicolored permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENOUNCE_THE_GUILDS, "Renounce the Guilds", "{1}{W}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().multicolored(),
            count: Amount::Fixed(1),
        },
    )
}
