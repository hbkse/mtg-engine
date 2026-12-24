use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

/// "A 1/1 green Minion creature token named Moloid with \"Whenever this
/// token attacks, you may mill a card.\""
pub fn token() -> CardDefinition {
    creature("Moloid", &[Color::Green], &["Minion"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever this token attacks, you may mill a card."),
    )
}
