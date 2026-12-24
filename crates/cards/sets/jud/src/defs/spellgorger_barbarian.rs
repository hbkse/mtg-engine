use crate::ids::SPELLGORGER_BARBARIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Spellgorger Barbarian: When this creature enters, discard a card at random.
// When this creature leaves the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLGORGER_BARBARIAN,
        "Spellgorger Barbarian",
        "{3}{R}",
        &["Human", "Nightmare", "Barbarian"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, discard a card at random."),
    )
    .with_ability(
        Ability::triggered(Trigger::this_leaves(), vec![], Effect::draw(1))
            .with_text("When this creature leaves the battlefield, draw a card."),
    )
}
