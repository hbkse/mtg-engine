use crate::ids::GLITTERING_WISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glittering Wish: You may reveal a multicolored card you own from outside the game and put it into your hand. Exile Glittering Wish.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLITTERING_WISH, "Glittering Wish", "{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any).multicolored(),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
