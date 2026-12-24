use crate::ids::BARTER_IN_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Barter in Blood: Each player sacrifices two creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARTER_IN_BLOOD, "Barter in Blood", "{2}{B}{B}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(2),
        },
    )
}
