use crate::ids::FORGOTTEN_CREATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Forgotten Creation: Skulk (This creature can't be blocked by creatures with greater power.)
// At the beginning of your upkeep, you may discard all the cards in your hand. If you do, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGOTTEN_CREATION,
        "Forgotten Creation",
        "{3}{U}",
        &["Zombie", "Horror"],
        3,
        3,
    )
    .with_ability(Ability::skulk())
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    }.named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("discarded"),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may discard all the cards in your hand. If you do, draw that many cards."),
    )
}
