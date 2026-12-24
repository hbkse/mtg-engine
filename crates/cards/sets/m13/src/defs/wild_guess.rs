use crate::ids::WILD_GUESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wild Guess: As an additional cost to cast this spell, discard a card. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILD_GUESS, "Wild Guess", "{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![], Effect::draw(2))
}
