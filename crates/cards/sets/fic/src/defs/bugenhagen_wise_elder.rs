use crate::helpers::*;
use crate::ids::BUGENHAGEN_WISE_ELDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaType};

// Bugenhagen, Wise Elder: Reach
// At the beginning of your upkeep, if you control a creature with power 7 or greater, draw a card.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUGENHAGEN_WISE_ELDER,
        "Bugenhagen, Wise Elder",
        "{1}{G}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(creatures_you_control().min_power(7), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your upkeep, if you control a creature with power 7 or greater, draw a card."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(
        &Color::ALL.map(ManaType::from_color),
    ))
}
