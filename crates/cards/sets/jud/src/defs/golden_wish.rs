use crate::ids::GOLDEN_WISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Golden Wish: You may reveal an artifact or enchantment card you own from outside the game and put it into your hand. Exile Golden Wish.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOLDEN_WISH, "Golden Wish", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Enchantment),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
