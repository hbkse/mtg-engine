use crate::ids::CUNNING_WISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cunning Wish: You may reveal an instant card you own from outside the game and put it into your hand. Exile Cunning Wish.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUNNING_WISH, "Cunning Wish", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Instant),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
