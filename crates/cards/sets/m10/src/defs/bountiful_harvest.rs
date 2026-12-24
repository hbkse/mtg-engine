use crate::helpers::*;
use crate::ids::BOUNTIFUL_HARVEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bountiful Harvest: You gain 1 life for each land you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOUNTIFUL_HARVEST, "Bountiful Harvest", "{4}{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        },
    )
}
