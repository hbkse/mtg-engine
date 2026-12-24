use crate::ids::INNOCENT_BLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Innocent Blood: Each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INNOCENT_BLOOD, "Innocent Blood", "{B}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        },
    )
}
