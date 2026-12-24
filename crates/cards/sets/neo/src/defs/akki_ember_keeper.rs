use crate::helpers::*;
use crate::ids::AKKI_EMBER_KEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Akki Ember-Keeper: Whenever a nontoken modified creature you control dies, create a 1/1 colorless Spirit creature token. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_EMBER_KEEPER,
        "Akki Ember-Keeper",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            // Rule 700.9: modified, judged as it last existed.
            Trigger::dies(creatures_you_control().token(false).modified(true)),
            vec![],
            Effect::create_tokens(token("neo", token_ids::SPIRIT_1_1_COLORLESS), 1),
        )
        .with_text("Whenever a nontoken modified creature you control dies, create a 1/1 colorless Spirit creature token."),
    )
}
