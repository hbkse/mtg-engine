use crate::helpers::*;
use crate::ids::AVISHKAR_RACEWAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Avishkar Raceway: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {T}: Add {C}.
// Max speed — {3}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(AVISHKAR_RACEWAY, "Avishkar Raceway")
        .with_ability(Ability::start_your_engines())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::max_speed(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("Max speed — {3}, {T}, Discard a card: Draw a card."),
        ))
}
