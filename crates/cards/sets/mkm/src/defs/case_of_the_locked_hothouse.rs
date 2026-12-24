use crate::helpers::*;
use crate::ids::CASE_OF_THE_LOCKED_HOTHOUSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Case of the Locked Hothouse: You may play an additional land on each of your turns.
// To solve — You control seven or more lands. (If unsolved, solve at the beginning of your end step.)
// Solved — You may look at the top card of your library any time, and you may play lands and cast creature and enchantment spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::case(
        CASE_OF_THE_LOCKED_HOTHOUSE,
        "Case of the Locked Hothouse",
        "{3}{G}",
    )
    // Rule 305.2.
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .to_solve(
        "You control seven or more lands.",
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().with_type(Land).you_control()),
            n: 7,
        },
    )
    .solved(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 305.1: playing a land, or casting a creature or enchantment
    // spell, from the top of the library.
    .solved(Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
            .with(Predicate::Type(vec![Land, Creature, Enchantment])),
    )))
}
