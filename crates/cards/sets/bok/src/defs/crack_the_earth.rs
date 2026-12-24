use crate::ids::CRACK_THE_EARTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Crack the Earth: Each player sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRACK_THE_EARTH, "Crack the Earth", "{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(1),
            },
        )
}
