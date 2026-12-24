use crate::helpers::*;
use crate::ids::BELEDROS_WITHERBLOOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Beledros Witherbloom: Flying
// At the beginning of each upkeep, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// Pay 10 life: Untap all lands you control. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELEDROS_WITHERBLOOM,
        "Beledros Witherbloom",
        "{5}{B}{G}",
        &["Elder", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(
                token("stx", token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES),
                1,
            ),
        )
        .with_text("At the beginning of each upkeep, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(10)],
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
        )
        .activate_only_once_each_turn()
        .with_text("Pay 10 life: Untap all lands you control. Activate only once each turn."),
    )
}
