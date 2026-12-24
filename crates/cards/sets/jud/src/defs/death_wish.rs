use crate::ids::DEATH_WISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Death Wish: You may put a card you own from outside the game into your hand. You lose half your life, rounded up. Exile Death Wish.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_WISH, "Death Wish", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any)),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    round_up: true,
                },
            },
            Effect::exile(Objects::This),
        ]),
    )
}
