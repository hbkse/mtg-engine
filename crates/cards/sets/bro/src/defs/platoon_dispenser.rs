use crate::helpers::*;
use crate::ids::PLATOON_DISPENSER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Platoon Dispenser: At the beginning of your end step, if you control two or more other creatures, draw a card.
// {3}{W}: Create a 1/1 colorless Soldier artifact creature token.
// Unearth {2}{W}{W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATOON_DISPENSER,
        "Platoon Dispenser",
        "{5}",
        &["Construct"],
        4,
        6,
    )
    .also_type(CardType::Artifact)
    // Rule 603.4: an intervening "if" clause.
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().other(), 2),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if you control two or more other creatures, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 1),
        )
        .with_text("{3}{W}: Create a 1/1 colorless Soldier artifact creature token."),
    )
    .with_ability(Ability::unearth("{2}{W}{W}"))
}
