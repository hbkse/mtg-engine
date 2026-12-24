use crate::helpers::*;
use crate::ids::POTION_OF_HEALING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Potion of Healing: When this artifact enters, draw a card.
// {W}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POTION_OF_HEALING, "Potion of Healing", "{1}{W}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{W}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
}
