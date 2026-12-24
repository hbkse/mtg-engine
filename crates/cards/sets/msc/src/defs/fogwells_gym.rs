use crate::helpers::*;
use crate::ids::FOGWELLS_GYM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Fogwell's Gym: {T}: Add {R}. This land deals 1 damage to you.
// {2}{R}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(FOGWELLS_GYM, "Fogwell's Gym")
        .with_ability(painful_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}{R}, {T}, Discard a card: Draw a card."),
        )
}
