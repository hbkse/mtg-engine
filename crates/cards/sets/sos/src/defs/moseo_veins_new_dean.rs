use crate::helpers::*;
use crate::ids::MOSEO_VEINS_NEW_DEAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moseo, Vein's New Dean: Flying
// When Moseo enters, create a 1/1 black and green Pest creature token with "Whenever this token attacks, you gain 1 life."
// Infusion — At the beginning of your end step, if you gained life this turn, return up to one target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSEO_VEINS_NEW_DEAN,
        "Moseo, Vein's New Dean",
        "{2}{B}",
        &["Bird", "Skeleton", "Warlock"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("sos", token_ids::PEST_1_1_BLACK_GREEN_WHENEVER_THIS_TOKEN_ATTACKS), 1))
            .with_text("When Moseo enters, create a 1/1 black and green Pest creature token with \"Whenever this token attacks, you gain 1 life.\""),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .max_mana_value_amount(Amount::life_gained_this_turn()),
            )
            .optional()],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Infusion — At the beginning of your end step, if you gained life this turn, return up to one target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn."),
    )
}
