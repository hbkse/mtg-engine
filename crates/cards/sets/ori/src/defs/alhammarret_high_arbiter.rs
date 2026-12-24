use crate::ids::ALHAMMARRET_HIGH_ARBITER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Alhammarret, High Arbiter: Flying
// As Alhammarret enters, each opponent reveals their hand. You choose the name of a nonland card revealed this way.
// Your opponents can't cast spells with the chosen name (as long as this creature is on the battlefield).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALHAMMARRET_HIGH_ARBITER,
        "Alhammarret, High Arbiter",
        "{5}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose_among_opponents_hands(
        EnterChoiceKind::NonlandCardName,
    ))
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().chosen_name(),
        casters: Who::Opponent,
    }))
}
