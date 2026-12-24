use crate::ids::ESIOR_WARDWING_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Esior, Wardwing Familiar: Flying
// Spells your opponents cast that target one or more commanders you control cost {3} more to cast.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESIOR_WARDWING_FAMILIAR,
        "Esior, Wardwing Familiar",
        "{1}{U}",
        &["Bird"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    // Rules 601.2f / 118.7, judged with the spell's chosen targets.
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .with(Predicate::Controller(ControllerFilter::Opponent))
            .targeting(ObjectFilter::permanent().commander().you_control()),
        amount: 3,
    }))
}
