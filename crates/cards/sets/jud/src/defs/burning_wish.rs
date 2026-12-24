use crate::ids::BURNING_WISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Burning Wish: You may reveal a sorcery card you own from outside the game and put it into your hand. Exile Burning Wish.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURNING_WISH, "Burning Wish", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Sorcery),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
