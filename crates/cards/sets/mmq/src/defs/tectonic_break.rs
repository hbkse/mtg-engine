use crate::ids::TECTONIC_BREAK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tectonic Break: Each player sacrifices X lands of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TECTONIC_BREAK, "Tectonic Break", "{X}{R}{R}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: Amount::X,
        },
    )
}
