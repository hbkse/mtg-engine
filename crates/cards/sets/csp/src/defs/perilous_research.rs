use crate::ids::PERILOUS_RESEARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Perilous Research: Draw two cards, then sacrifice a permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERILOUS_RESEARCH, "Perilous Research", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
