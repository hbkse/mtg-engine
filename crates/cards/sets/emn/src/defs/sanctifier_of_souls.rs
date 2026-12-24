use crate::helpers::*;
use crate::ids::SANCTIFIER_OF_SOULS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sanctifier of Souls: Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
// {2}{W}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTIFIER_OF_SOULS,
        "Sanctifier of Souls",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another creature you control enters, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{W}"),
                Cost::exile_cards(creature_card_in_your_graveyard(), 1),
            ],
            vec![],
            Effect::create_tokens(token("emn", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("{2}{W}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying."),
    )
}
