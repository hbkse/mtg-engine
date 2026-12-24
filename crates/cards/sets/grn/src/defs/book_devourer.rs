use crate::ids::BOOK_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Book Devourer: Trample
// Whenever this creature deals combat damage to a player, you may discard all the cards in your hand. If you do, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOOK_DEVOURER, "Book Devourer", "{5}{R}", &["Beast"], 4, 5)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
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
            .with_text("Whenever this creature deals combat damage to a player, you may discard all the cards in your hand. If you do, draw that many cards."),
        )
}
