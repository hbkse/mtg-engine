use crate::helpers::*;
use crate::ids::PHYREXIAN_WARHORSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Phyrexian Warhorse: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// When this creature enters, if it was kicked, create a 1/1 white Soldier creature token.
// {1}, Sacrifice another creature: This creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_WARHORSE,
        "Phyrexian Warhorse",
        "{3}{B}",
        &["Phyrexian", "Horse"],
        3,
        3,
    )
    .with_ability(Ability::kicker("{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("When this creature enters, if it was kicked, create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("{1}, Sacrifice another creature: This creature gets +2/+1 until end of turn."),
    )
}
