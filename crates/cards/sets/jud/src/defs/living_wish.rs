use crate::ids::LIVING_WISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Living Wish: You may reveal a creature or land card you own from outside the game and put it into your hand. Exile Living Wish.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIVING_WISH, "Living Wish", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .with_type(CardType::Land),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
