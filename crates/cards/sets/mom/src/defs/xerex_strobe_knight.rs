use crate::helpers::*;
use crate::ids::XEREX_STROBE_KNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Xerex Strobe-Knight: Flying, vigilance
// {T}: Create a 2/2 white and blue Knight creature token with vigilance. Activate only if you've cast two or more spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XEREX_STROBE_KNIGHT,
        "Xerex Strobe-Knight",
        "{2}{U}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 601.2i: only cast spells count.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::cast(Who::You, ObjectFilter::spell())),
                n: 2,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("mom", token_ids::KNIGHT_2_2_WHITE_BLUE), 1),
            )
        })
        .with_text("{T}: Create a 2/2 white and blue Knight creature token with vigilance. Activate only if you've cast two or more spells this turn."),
    )
}
