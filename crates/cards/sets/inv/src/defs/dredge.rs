use crate::ids::DREDGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dredge: Sacrifice a creature or land.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREDGE, "Dredge", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
                count: Amount::Fixed(1),
            },
            Effect::draw(1),
        ]),
    )
}
