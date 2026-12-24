use crate::ids::TREMBLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tremble: Each player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREMBLE, "Tremble", "{1}{R}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: Amount::Fixed(1),
        },
    )
}
