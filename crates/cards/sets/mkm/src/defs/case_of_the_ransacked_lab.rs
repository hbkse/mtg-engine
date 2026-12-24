use crate::helpers::*;
use crate::ids::CASE_OF_THE_RANSACKED_LAB;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Case of the Ransacked Lab: Instant and sorcery spells you cast cost {1} less to cast.
// To solve — You've cast four or more instant and sorcery spells this turn. (If unsolved, solve at the beginning of your end step.)
// Solved — Whenever you cast an instant or sorcery spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::case(
        CASE_OF_THE_RANSACKED_LAB,
        "Case of the Ransacked Lab",
        "{2}{U}",
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[Instant, Sorcery]),
        amount: 1,
        per: None,
    }))
    .to_solve(
        "You've cast four or more instant and sorcery spells this turn.",
        Condition::AmountAtLeast {
            amount: Amount::spells_cast_this_turn(instant_or_sorcery_spell()),
            n: 4,
        },
    )
    .solved(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, draw a card."),
    )
}
