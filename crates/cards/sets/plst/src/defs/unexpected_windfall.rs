use crate::helpers::token;
use crate::ids::UNEXPECTED_WINDFALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unexpected Windfall: As an additional cost to cast this spell, discard a card.
// Draw two cards and create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNEXPECTED_WINDFALL, "Unexpected Windfall", "{2}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("afr", token_ids::TREASURE), 2),
            ]),
        )
}
